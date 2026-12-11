use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::{Value, json};

fn entry(id: &str, name: &str, transport: &str, config_path: &str, steps: &[&str], snippet: String) -> Value {
    json!({
        "id": id,
        "name": name,
        "transport": transport,
        "config_path": config_path,
        "steps": steps,
        "snippet": snippet,
    })
}

/// Parse (host, port) out of an APP_URL-ish base string.
pub fn parse_app_url(base: &str) -> (String, u16) {
    let fallback = ("127.0.0.1".to_string(), 8000);
    let Some((_, rest)) = base.split_once("://") else {
        return fallback;
    };
    let authority = rest.split('/').next().unwrap_or_default();
    if authority.is_empty() {
        return fallback;
    }
    if let Some((host, port)) = authority.rsplit_once(':') {
        if !host.is_empty() {
            if let Ok(port) = port.parse::<u16>() {
                return (host.to_string(), port);
            }
        }
    }
    (authority.to_string(), 8000)
}

/// The endpoint the server binds today: SERVER_PORT wins for the
/// port (framework server config), APP_URL supplies display host.
pub fn current_endpoint() -> (String, u16) {
    let (host, mut port) = parse_app_url(&std::env::var("APP_URL").unwrap_or_default());
    if let Ok(raw) = std::env::var("SERVER_PORT") {
        if let Ok(parsed) = raw.trim().parse::<u16>() {
            if parsed > 0 {
                port = parsed;
            }
        }
    }
    (host, port)
}

pub fn build_app_url(host: &str, port: u16) -> String {
    format!("http://{host}:{port}")
}

/// Rewrite APP_URL / SERVER_HOST / SERVER_PORT in .env content,
/// appending whichever are missing, preserving everything else.
pub fn rewrite_env_lines(content: &str, host: &str, port: u16) -> String {
    let app_url = build_app_url(host, port);
    let (mut seen_url, mut seen_host, mut seen_port) = (false, false, false);
    let mut lines: Vec<String> = Vec::new();
    for line in content.lines() {
        if line.starts_with("APP_URL=") {
            lines.push(format!("APP_URL={app_url}"));
            seen_url = true;
        } else if line.starts_with("SERVER_HOST=") {
            lines.push(format!("SERVER_HOST={host}"));
            seen_host = true;
        } else if line.starts_with("SERVER_PORT=") {
            lines.push(format!("SERVER_PORT={port}"));
            seen_port = true;
        } else {
            lines.push(line.to_string());
        }
    }
    if !seen_host {
        lines.push(format!("SERVER_HOST={host}"));
    }
    if !seen_port {
        lines.push(format!("SERVER_PORT={port}"));
    }
    if !seen_url {
        lines.push(format!("APP_URL={app_url}"));
    }
    lines.join("\n") + "\n"
}

/// Change the server endpoint in .env (SERVER_HOST / SERVER_PORT /
/// APP_URL). The bind test rejects ports already in use. Takes
/// effect on restart — a running process cannot rebind mid-request.
pub async fn update_endpoint(request: Request) -> laravel::Result<Json<Value>> {
    let fail = |error: &str| Json(json!({ "ok": false, "error": error }));
    let body: Value = match request.json() {
        Ok(value) => value,
        Err(_) => return Ok(fail("request body must be JSON with port and optional host")),
    };
    let Some(port_u64) = body.get("port").and_then(Value::as_u64) else {
        return Ok(fail("port is required (integer between 1024 and 65535)"));
    };
    if !(1024..=65535).contains(&port_u64) {
        return Ok(fail("port must be between 1024 and 65535"));
    }
    let port = port_u64 as u16;
    let (current_host, current_port) = current_endpoint();
    let host = body
        .get("host")
        .and_then(Value::as_str)
        .map(|s| s.to_string())
        .unwrap_or(current_host);
    if host != "127.0.0.1" && host != "localhost" {
        return Ok(fail("host must be 127.0.0.1 or localhost (Engram stays local-only)"));
    }
    if port != current_port {
        match std::net::TcpListener::bind((host.as_str(), port)) {
            Ok(listener) => drop(listener),
            Err(error) => {
                return Ok(fail(&format!("port {port} is not available on {host}: {error}")));
            }
        }
    }
    let content = match std::fs::read_to_string(".env") {
        Ok(content) => content,
        Err(error) => return Ok(fail(&format!("could not read .env: {error}"))),
    };
    let updated = rewrite_env_lines(&content, &host, port);
    if let Err(error) = std::fs::write(".env", updated) {
        return Ok(fail(&format!("could not write .env: {error}")));
    }
    let app_url = build_app_url(&host, port);
    Ok(Json(json!({
        "ok": true,
        "app_url": app_url,
        "mcp_url": format!("{app_url}/api/mcp"),
        "restart_required": true,
    })))
}

/// Resolve the configured vault path (VAULT_PATH env, relative to
/// the server home when not absolute).
pub fn resolve_vault_path(home: &std::path::Path) -> std::path::PathBuf {
    let raw = std::env::var("VAULT_PATH").unwrap_or_else(|_| "vault".to_string());
    let path = std::path::PathBuf::from(&raw);
    if path.is_absolute() {
        path
    } else {
        home.join(path)
    }
}

fn path_string(path: &std::path::Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

/// Filesystem layout of the running app, for inspection and
/// customization by users and filesystem-capable agents. Paths and
/// existence only — never file contents or secrets.
pub fn app_files_info(home: &std::path::Path, vault_path: &std::path::Path) -> Value {
    let database = home.join("storage/app/engram.sqlite");
    json!({
        "home": path_string(home),
        "env_file": path_string(&home.join(".env")),
        "database_path": path_string(&database),
        "database_exists": database.exists(),
        "logs_dir": path_string(&home.join("storage/logs")),
        "vault_path": path_string(vault_path),
        "public_dir": path_string(&home.join("public")),
        "migrations_dir": path_string(&home.join("database/migrations")),
        "views_dir": path_string(&home.join("resources/views")),
    })
}

/// Per-harness MCP configuration snippets for the given endpoint URL.
/// Formats verified against each harness's documentation.
pub fn harness_configs(url: &str) -> Vec<Value> {
    vec![
        entry(
            "opencode",
            "OpenCode",
            "HTTP",
            "opencode.json (project root) or ~/.config/opencode/opencode.json (global)",
            &[
                "Paste the snippet (already present in this repo's opencode.json).",
                "Restart OpenCode from a terminal opened in this repo.",
                "Ask the agent to call context to verify tools appear.",
            ],
            format!(
                "{{\n  \"mcp\": {{\n    \"engram\": {{ \"type\": \"remote\", \"url\": \"{url}\", \"enabled\": true }}\n  }}\n}}"
            ),
        ),
        entry(
            "claude-code",
            "Claude Code",
            "HTTP",
            ".mcp.json (project) or user config via claude mcp add",
            &[
                "Paste the snippet into .mcp.json, or run: claude mcp add --transport http -s user engram <url>",
                "Approve the project server when Claude Code prompts.",
                "Run /mcp inside Claude Code to verify.",
            ],
            format!("{{\n  \"mcpServers\": {{\n    \"engram\": {{ \"type\": \"http\", \"url\": \"{url}\" }}\n  }}\n}}"),
        ),
        entry(
            "cursor",
            "Cursor",
            "HTTP",
            ".cursor/mcp.json (project) or ~/.cursor/mcp.json (global)",
            &[
                "Paste the snippet, then refresh MCP servers in Cursor settings.",
                "Confirm engram shows as connected with 13 tools.",
            ],
            format!(
                "{{\n  \"mcpServers\": {{\n    \"engram\": {{ \"url\": \"{url}\", \"transportType\": \"http\" }}\n  }}\n}}"
            ),
        ),
        entry(
            "vscode",
            "VS Code (Copilot)",
            "HTTP",
            ".vscode/mcp.json (workspace)",
            &[
                "Paste the snippet, open the chat MCP section, and start the engram server.",
                "Newer VS Code builds also read the portable root .mcp.json.",
            ],
            format!("{{\n  \"servers\": {{\n    \"engram\": {{ \"type\": \"http\", \"url\": \"{url}\" }}\n  }}\n}}"),
        ),
        entry(
            "codex",
            "Muse",
            "HTTP",
            "~/.codex/config.toml (shared by CLI, IDE extension, desktop app)",
            &[
                "Append the snippet to config.toml, or run: codex mcp add engram --url <url>",
                "Type /mcp inside Codex to verify it connected.",
                "Project .codex/config.toml only loads for trusted projects.",
            ],
            format!("[mcp_servers.engram]\nurl = \"{url}\"\n"),
        ),
        entry(
            "commandcode",
            "Command Code",
            "HTTP",
            ".mcp.json (project, shared with Claude Code) or ~/.commandcode/mcp.json (user)",
            &[
                "The committed root .mcp.json already covers project scope.",
                "Or run: cmd mcp add --transport http --scope user engram <url>",
                "Type /mcp in Command Code to verify.",
            ],
            format!("{{\n  \"mcpServers\": {{\n    \"engram\": {{ \"type\": \"http\", \"url\": \"{url}\" }}\n  }}\n}}"),
        ),
        entry(
            "kilo",
            "Kilo CLI",
            "HTTP",
            "kilo.json (project) or ~/.config/kilo/kilo.json (global)",
            &[
                "Kilo CLI is an OpenCode fork: same remote shape as OpenCode.",
                "Restart Kilo CLI after editing; tools appear automatically.",
            ],
            format!(
                "{{\n  \"mcp\": {{\n    \"engram\": {{ \"type\": \"remote\", \"url\": \"{url}\", \"enabled\": true }}\n  }}\n}}"
            ),
        ),
        entry(
            "hermes",
            "Hermes Agent",
            "HTTP",
            "~/.hermes/config.yaml (or $HERMES_HOME/config.yaml)",
            &[
                "Merge the snippet under the top-level mcp_servers key.",
                "Restart Hermes; tools appear prefixed mcp_engram_.",
            ],
            format!("mcp_servers:\n  engram:\n    url: \"{url}\"\n"),
        ),
        entry(
            "windsurf-devin",
            "Windsurf / Devin Desktop",
            "HTTP",
            "~/.codeium/windsurf/mcp_config.json (legacy) or %APPDATA%/devin/mcp_config.json",
            &[
                "Paste the snippet, then press refresh in the MCP panel.",
                "Check which file your build reads via Open MCP config file.",
            ],
            format!("{{\n  \"mcpServers\": {{\n    \"engram\": {{ \"url\": \"{url}\" }}\n  }}\n}}"),
        ),
        entry(
            "zed",
            "Zed",
            "HTTP",
            "Zed settings.json (Settings, AI, MCP Servers)",
            &[
                "Add a Remote Server in the MCP settings UI, or paste the snippet into settings (JSONC).",
                "Enable the server in the agent panel.",
            ],
            format!("{{\n  \"context_servers\": {{\n    \"engram\": {{ \"url\": \"{url}\" }}\n  }}\n}}"),
        ),
        entry(
            "claude-desktop",
            "Claude Desktop",
            "Stdio bridge",
            "%APPDATA%/Claude/claude_desktop_config.json (Windows)",
            &[
                "Claude Desktop config only supports stdio servers, so register the bridge (it forwards to Engram over HTTP).",
                "The setup script writes absolute paths for you: scripts/setup-mcp.ps1 -Harness claude-desktop",
                "Restart Claude Desktop; a bare url entry would be ignored.",
            ],
            format!(
                "{{\n  \"mcpServers\": {{\n    \"engram\": {{\n      \"command\": \"python\",\n      \"args\": [\"<engram-repo>/mcp-bridge/engram_mcp_bridge.py\"],\n      \"env\": {{ \"ENGRAM_MCP_URL\": \"{url}\" }}\n    }}\n  }}\n}}"
            ),
        ),
        entry(
            "kilo-vscode",
            "Kilo Code VS Code extension (legacy)",
            "Stdio bridge",
            "VS Code global storage: Code/User/globalStorage/kilocode.kilocode/mcp_settings.json",
            &[
                "The legacy extension host is stdio-only; register the bridge there.",
                "Path varies by VS Code flavor (Code, Insiders, OSS); or use Settings, MCP Servers in the UI.",
                "Restart VS Code after editing.",
            ],
            format!(
                "{{\n  \"mcpServers\": {{\n    \"engram\": {{\n      \"command\": \"python\",\n      \"args\": [\"<engram-repo>/mcp-bridge/engram_mcp_bridge.py\"],\n      \"env\": {{ \"ENGRAM_MCP_URL\": \"{url}\" }}\n    }}\n  }}\n}}"
            ),
        ),
    ]
}

pub async fn mcp_setup() -> Page {
    let base = std::env::var("APP_URL").unwrap_or_else(|_| "http://127.0.0.1:8000".to_string());
    let mcp_url = format!("{}/api/mcp", base.trim_end_matches('/'));

    let tools: Vec<Value> = crate::http::handlers::mcp::tool_definitions()
        .as_array()
        .map(|defs| {
            defs.iter()
                .map(|def| {
                    json!({
                        "name": def.get("name").and_then(Value::as_str).unwrap_or_default(),
                        "description": def.get("description").and_then(Value::as_str).unwrap_or_default(),
                    })
                })
                .collect()
        })
        .unwrap_or_default();

    let harnesses = harness_configs(&mcp_url);
    let (endpoint_host, endpoint_port) = current_endpoint();
    let home = std::env::current_dir().unwrap_or_default();
    let vault_path = resolve_vault_path(&home);
    let files = app_files_info(&home, &vault_path);

    inertia::render(
        "McpSetup/Index",
        props! { mcp_url => mcp_url, host => endpoint_host, port => endpoint_port, tools => tools, harnesses => harnesses, files => files },
    )
}
