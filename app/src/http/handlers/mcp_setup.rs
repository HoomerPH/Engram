use laravel::inertia::{self, Page, props};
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

/// Resolve the configured vault path (VAULT_PATH env, relative to
/// the server home when not absolute).
pub fn resolve_vault_path(home: &std::path::Path) -> std::path::PathBuf {
    let raw = std::env::var("VAULT_PATH").unwrap_or_else(|_| "vault".to_string());
    let path = std::path::PathBuf::from(&raw);
    if path.is_absolute() { path } else { home.join(path) }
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
            "opencode.json (project root only - never the global config)",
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
            ".mcp.json (project root)",
            &[
                "Paste the snippet into the repo .mcp.json (engram project:init writes it for you). Avoid user-scoped installs (claude mcp add -s user): they break per-project isolation.",
                "Approve the project server when Claude Code prompts.",
                "Run /mcp inside Claude Code to verify.",
            ],
            format!("{{\n  \"mcpServers\": {{\n    \"engram\": {{ \"type\": \"http\", \"url\": \"{url}\" }}\n  }}\n}}"),
        ),
        entry(
            "cursor",
            "Cursor",
            "HTTP",
            ".cursor/mcp.json (project root)",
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
                "Append the snippet to the project .codex/config.toml (trusted projects only), or run: codex mcp add engram --url <url>.",
                "Caution: the shared ~/.codex/config.toml is global scope - every repo using Codex would talk to this one instance, breaking per-project isolation.",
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
                "Avoid --scope user installs: global scope breaks per-project isolation (one instance for every repo).",
                "Type /mcp in Command Code to verify.",
            ],
            format!("{{\n  \"mcpServers\": {{\n    \"engram\": {{ \"type\": \"http\", \"url\": \"{url}\" }}\n  }}\n}}"),
        ),
        entry(
            "kilo",
            "Kilo CLI",
            "HTTP",
            "kilo.json (project root)",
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
                "Caution: Hermes config is global-only, so Hermes always talks to the instance in this snippet whichever repo launched it - point it at the instance you use most.",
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
                "Caution: this config is global-only, so it always reaches this one instance regardless of the repo - use it only if sharing one instance is what you want.",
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
                "Caution: Zed settings are global, so this reaches one instance from every project.",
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
                "Caution: Claude Desktop config is global-only - the bridge always forwards to the instance in this snippet, from every project.",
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
                "Caution: this legacy extension config is global-only and always reaches this one instance.",
            ],
            format!(
                "{{\n  \"mcpServers\": {{\n    \"engram\": {{\n      \"command\": \"python\",\n      \"args\": [\"<engram-repo>/mcp-bridge/engram_mcp_bridge.py\"],\n      \"env\": {{ \"ENGRAM_MCP_URL\": \"{url}\" }}\n    }}\n  }}\n}}"
            ),
        ),
    ]
}

/// This instance's place in the per-project registry: slug
/// (ENGRAM_SLUG, empty for a legacy single instance), the
/// Engram home, and every registered project with its port.
pub fn project_info(engram_home: &std::path::Path, slug: &str) -> Value {
    let registry = crate::projects::load_registry(engram_home);
    json!({
        "slug": slug,
        "engram_home": path_string(engram_home),
        "registry_path": path_string(&crate::projects::registry_path(engram_home)),
        "projects": registry
            .projects
            .iter()
            .map(|project| {
                json!({
                    "slug": project.slug,
                    "port": project.port,
                    "repo_path": project.repo_path,
                })
            })
            .collect::<Vec<_>>(),
    })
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
    let home = std::env::current_dir().unwrap_or_default();
    let vault_path = resolve_vault_path(&home);
    let files = app_files_info(&home, &vault_path);
    let slug = std::env::var("ENGRAM_SLUG").unwrap_or_default();
    let project = project_info(&crate::projects::engram_home(), &slug);

    inertia::render(
        "McpSetup/Index",
        props! { mcp_url => mcp_url, tools => tools, harnesses => harnesses, files => files, project => project },
    )
}
