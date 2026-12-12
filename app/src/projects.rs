use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// First port handed out to a registered project instance.
pub const PORT_BASE: u16 = 18200;
/// How many candidate ports allocation scans before giving up.
const PORT_RANGE: u16 = 400;

/// One registered project instance (one port, one vault, one DB).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ProjectEntry {
    pub slug: String,
    pub port: u16,
    #[serde(default)]
    pub repo_path: Option<String>,
    #[serde(default)]
    pub created_at: u64,
}

/// On-disk registry of every project this machine's Engram knows.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Registry {
    #[serde(default = "default_version")]
    pub version: u32,
    #[serde(default)]
    pub projects: Vec<ProjectEntry>,
}

fn default_version() -> u32 {
    1
}

impl Default for Registry {
    fn default() -> Self {
        Self {
            version: 1,
            projects: Vec::new(),
        }
    }
}

/// Engram home: ENGRAM_HOME when set, else ~/.engram.
pub fn engram_home() -> PathBuf {
    if let Ok(home) = std::env::var("ENGRAM_HOME") {
        if !home.trim().is_empty() {
            return PathBuf::from(home);
        }
    }
    let base = std::env::var("HOME")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .or_else(|| std::env::var("USERPROFILE").ok())
        .unwrap_or_else(|| ".".to_string());
    PathBuf::from(base).join(".engram")
}

pub fn registry_path(home: &Path) -> PathBuf {
    home.join("registry.json")
}

pub fn instance_dir(home: &Path, slug: &str) -> PathBuf {
    home.join("projects").join(slug)
}

/// Forward-slash path form for env values (sqlite URLs, .env lines),
/// without the `//?/` verbatim prefix Windows canonicalize adds.
fn fwd(path: &Path) -> String {
    let slashed = path.to_string_lossy().replace('\\', "/");
    slashed.strip_prefix("//?/").unwrap_or(&slashed).to_string()
}

/// Environment that turns a server process into this instance.
/// Process env beats the bundled .env (dotenv does not override),
/// which is what lets many instances share one binary and one
/// server home (assets/migrations) while keeping separate
/// port, vault and database.
pub fn instance_env(home: &Path, entry: &ProjectEntry) -> Vec<(String, String)> {
    let dir = instance_dir(home, &entry.slug);
    let db = fwd(&dir.join("engram.sqlite"));
    vec![
        ("ENGRAM_HOME".to_string(), fwd(home)),
        ("ENGRAM_SLUG".to_string(), entry.slug.clone()),
        ("SERVER_HOST".to_string(), "127.0.0.1".to_string()),
        ("SERVER_PORT".to_string(), entry.port.to_string()),
        ("APP_URL".to_string(), format!("http://127.0.0.1:{}", entry.port)),
        ("VAULT_PATH".to_string(), fwd(&dir.join("vault"))),
        ("DB_DATABASE".to_string(), db.clone()),
        (
            "DATABASE_URL".to_string(),
            format!("sqlite://{db}?mode=rwc&journal_mode=wal&synchronous=normal&busy_timeout=5000"),
        ),
    ]
}

/// Slugs are directory names and registry keys: lowercase
/// alphanumerics and single dashes, 1-48 chars.
pub fn validate_slug(slug: &str) -> Result<(), String> {
    let valid_char = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
    if slug.is_empty() || slug.len() > 48 {
        return Err("slug must be 1-48 characters".to_string());
    }
    if !slug.chars().all(valid_char) {
        return Err("slug may only contain lowercase letters, digits and '-'".to_string());
    }
    if slug.starts_with('-') || slug.ends_with('-') || slug.contains("--") {
        return Err("slug must start and end alphanumeric, without '--'".to_string());
    }
    Ok(())
}

pub fn load_registry(home: &Path) -> Registry {
    let path = registry_path(home);
    let Ok(content) = std::fs::read_to_string(&path) else {
        return Registry::default();
    };
    serde_json::from_str(&content).unwrap_or_default()
}

/// Atomic save: write a temp file, then rename over the registry.
pub fn save_registry(home: &Path, registry: &Registry) -> Result<(), String> {
    std::fs::create_dir_all(home).map_err(|e| e.to_string())?;
    let body = serde_json::to_string_pretty(registry).map_err(|e| e.to_string())?;
    let tmp = home.join(format!("registry.json.tmp-{}", std::process::id()));
    std::fs::write(&tmp, body + "\n").map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, registry_path(home)).map_err(|e| e.to_string())
}

/// Lowest free port at/after PORT_BASE that no registered project
/// owns and that can actually be bound right now.
pub fn allocate_port(registry: &Registry) -> Result<u16, String> {
    for offset in 0..PORT_RANGE {
        let port = PORT_BASE + offset;
        if registry.projects.iter().any(|p| p.port == port) {
            continue;
        }
        if std::net::TcpListener::bind(("127.0.0.1", port)).is_ok() {
            return Ok(port);
        }
    }
    Err(format!("no free port in {PORT_BASE}..{}", PORT_BASE + PORT_RANGE))
}

fn epoch_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Register a project: validate slug, allocate its permanent
/// port, create its central store layout, persist the registry.
pub fn register_project(home: &Path, slug: &str, repo_path: Option<&Path>) -> Result<ProjectEntry, String> {
    validate_slug(slug)?;
    let mut registry = load_registry(home);
    if registry.projects.iter().any(|p| p.slug == slug) {
        return Err(format!("project '{slug}' is already registered"));
    }
    let port = allocate_port(&registry)?;
    let entry = ProjectEntry {
        slug: slug.to_string(),
        port,
        repo_path: repo_path.map(|p| fwd(p)),
        created_at: epoch_secs(),
    };
    let dir = instance_dir(home, slug);
    std::fs::create_dir_all(dir.join("vault/Inbox")).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(dir.join("vault/projects")).map_err(|e| e.to_string())?;
    registry.projects.push(entry.clone());
    save_registry(home, &registry)?;
    Ok(entry)
}

/// Remove a project from the registry only. The central store
/// (vault + DB) is archived in place, never deleted.
pub fn unregister_project(home: &Path, slug: &str) -> Result<ProjectEntry, String> {
    let mut registry = load_registry(home);
    let Some(index) = registry.projects.iter().position(|p| p.slug == slug) else {
        return Err(format!("project '{slug}' is not registered"));
    };
    let entry = registry.projects.remove(index);
    save_registry(home, &registry)?;
    Ok(entry)
}

/// MCP endpoint URL for a project port.
pub fn mcp_url(port: u16) -> String {
    format!("http://127.0.0.1:{port}/api/mcp")
}

struct RepoTarget {
    relative: &'static str,
    parent_key: &'static str,
    entry: Value,
    create_if_missing: bool,
}

fn repo_targets(url: &str) -> Vec<RepoTarget> {
    let remote = || json!({ "type": "remote", "url": url, "enabled": true });
    vec![
        RepoTarget {
            relative: ".mcp.json",
            parent_key: "mcpServers",
            entry: json!({ "type": "http", "url": url }),
            create_if_missing: true,
        },
        RepoTarget {
            relative: ".cursor/mcp.json",
            parent_key: "mcpServers",
            entry: json!({ "url": url, "transportType": "http" }),
            create_if_missing: false,
        },
        RepoTarget {
            relative: ".vscode/mcp.json",
            parent_key: "servers",
            entry: json!({ "type": "http", "url": url }),
            create_if_missing: false,
        },
        RepoTarget {
            relative: "opencode.json",
            parent_key: "mcp",
            entry: remote(),
            create_if_missing: false,
        },
        RepoTarget {
            relative: "kilo.json",
            parent_key: "mcp",
            entry: remote(),
            create_if_missing: false,
        },
        RepoTarget {
            relative: ".kilo/kilo.json",
            parent_key: "mcp",
            entry: remote(),
            create_if_missing: false,
        },
    ]
}

/// Point a repo's harness configs at this instance's endpoint.
/// The standard .mcp.json is created when missing; harness-
/// specific files are only augmented when they already exist.
/// Unparseable files (e.g. JSONC with comments) are left
/// untouched and reported. Returns one report line per target
/// considered.
pub fn augment_repo_configs(repo: &Path, url: &str) -> Vec<String> {
    let mut report = Vec::new();
    for target in repo_targets(url) {
        let path = repo.join(target.relative);
        if !path.exists() && !target.create_if_missing {
            continue;
        }
        if let Some(parent) = path.parent() {
            if let Err(error) = std::fs::create_dir_all(parent) {
                report.push(format!("{}: skipped ({} )", target.relative, error));
                continue;
            }
        }
        let existed = path.exists();
        let mut root: Value = if existed {
            match std::fs::read_to_string(&path) {
                Ok(content) => match serde_json::from_str::<Value>(&content) {
                    Ok(value) => value,
                    Err(_) => {
                        report.push(format!("{}: skipped (not plain JSON; add manually)", target.relative));
                        continue;
                    }
                },
                Err(error) => {
                    report.push(format!("{}: skipped ({error})", target.relative));
                    continue;
                }
            }
        } else {
            json!({})
        };
        let Some(object) = root.as_object_mut() else {
            report.push(format!("{}: skipped (top level is not an object)", target.relative));
            continue;
        };
        let parent = object.entry(target.parent_key.to_string()).or_insert_with(|| json!({}));
        if !parent.is_object() {
            report.push(format!(
                "{}: skipped ('{}' is not an object)",
                target.relative, target.parent_key
            ));
            continue;
        }
        parent
            .as_object_mut()
            .unwrap()
            .insert("engram".to_string(), target.entry);
        match serde_json::to_string_pretty(&root) {
            Ok(body) => match std::fs::write(&path, body + "\n") {
                Ok(()) => report.push(format!(
                    "{}: {}",
                    target.relative,
                    if existed { "updated" } else { "created" }
                )),
                Err(error) => report.push(format!("{}: skipped ({error})", target.relative)),
            },
            Err(error) => report.push(format!("{}: skipped ({error})", target.relative)),
        }
    }
    report
}
