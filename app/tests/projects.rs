use std::path::{Path, PathBuf};

use app::projects;
use serde_json::{Value, json};

fn fresh_home(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("engram-projects-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn read_json(path: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

#[test]
fn slug_validation() {
    for ok in ["engram", "sideproj-garbage-1", "a1", "x"] {
        assert!(projects::validate_slug(ok).is_ok(), "want ok: {ok}");
    }
    for bad in ["", "Engram", "-x", "x-", "a--b", "a_b", "../x", "a b"] {
        assert!(projects::validate_slug(bad).is_err(), "want err: {bad}");
    }
    assert!(projects::validate_slug(&"a".repeat(49)).is_err());
}

#[test]
fn register_allocates_distinct_stable_ports_and_persists() {
    let home = fresh_home("register");
    let alpha = projects::register_project(&home, "alpha", None).unwrap();
    let beta = projects::register_project(&home, "beta", None).unwrap();
    assert_ne!(alpha.port, beta.port);
    assert!(alpha.port >= projects::PORT_BASE);

    // Duplicate slug rejected.
    assert!(projects::register_project(&home, "alpha", None).is_err());

    // Round-trip through disk: ports are stable.
    let loaded = projects::load_registry(&home);
    assert_eq!(loaded.projects.len(), 2);
    assert_eq!(loaded.projects[0].port, alpha.port);
    assert_eq!(loaded.projects[1].port, beta.port);

    // Store layout created.
    assert!(projects::instance_dir(&home, "alpha").join("vault/Inbox").is_dir());

    // Unregister keeps the store on disk.
    let removed = projects::unregister_project(&home, "alpha").unwrap();
    assert_eq!(removed.slug, "alpha");
    assert!(projects::instance_dir(&home, "alpha").exists());
    let loaded = projects::load_registry(&home);
    assert_eq!(loaded.projects.len(), 1);
    assert_eq!(loaded.projects[0].slug, "beta");
    assert!(projects::unregister_project(&home, "alpha").is_err());

    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn instance_env_points_at_the_instance_store() {
    let home = PathBuf::from("/tmp/engram-home");
    let entry = projects::ProjectEntry {
        slug: "demo".to_string(),
        port: 18333,
        repo_path: None,
        created_at: 0,
    };
    let env: std::collections::HashMap<String, String> = projects::instance_env(&home, &entry).into_iter().collect();
    assert_eq!(env["SERVER_PORT"], "18333");
    assert_eq!(env["SERVER_HOST"], "127.0.0.1");
    assert_eq!(env["APP_URL"], "http://127.0.0.1:18333");
    assert_eq!(env["ENGRAM_SLUG"], "demo");
    assert!(
        env["VAULT_PATH"].ends_with("projects/demo/vault"),
        "{}",
        env["VAULT_PATH"]
    );
    assert!(
        env["DATABASE_URL"].contains("projects/demo/engram.sqlite"),
        "{}",
        env["DATABASE_URL"]
    );
}

#[test]
fn augment_creates_mcp_json_and_merges_existing_configs() {
    let repo = fresh_home("augment");
    let url = "http://127.0.0.1:18444/api/mcp";

    // Empty repo: only the standard .mcp.json is created.
    let report = projects::augment_repo_configs(&repo, url);
    assert_eq!(report, vec![".mcp.json: created".to_string()]);
    let mcp = read_json(&repo.join(".mcp.json"));
    assert_eq!(mcp["mcpServers"]["engram"]["url"], json!(url));
    assert_eq!(mcp["mcpServers"]["engram"]["type"], json!("http"));
    assert!(!repo.join(".cursor/mcp.json").exists());
    assert!(!repo.join("opencode.json").exists());

    // Existing harness files are merged, others preserved.
    std::fs::write(
        repo.join("opencode.json"),
        "{\"mcp\":{\"other\":{\"type\":\"remote\",\"url\":\"http://127.0.0.1:9/x\",\"enabled\":true}}}",
    )
    .unwrap();
    std::fs::create_dir_all(repo.join(".cursor")).unwrap();
    std::fs::write(repo.join(".cursor/mcp.json"), "{}").unwrap();
    std::fs::create_dir_all(repo.join(".vscode")).unwrap();
    std::fs::write(repo.join(".vscode/mcp.json"), "{ not json").unwrap();

    let report = projects::augment_repo_configs(&repo, url);
    assert!(report.contains(&".cursor/mcp.json: updated".to_string()), "{report:?}");
    assert!(report.contains(&"opencode.json: updated".to_string()), "{report:?}");
    assert!(
        report.iter().any(|line| line.starts_with(".vscode/mcp.json: skipped")),
        "{report:?}"
    );
    assert_eq!(
        std::fs::read_to_string(repo.join(".vscode/mcp.json")).unwrap(),
        "{ not json"
    );

    let opencode = read_json(&repo.join("opencode.json"));
    assert_eq!(opencode["mcp"]["engram"]["url"], json!(url));
    assert_eq!(opencode["mcp"]["engram"]["type"], json!("remote"));
    assert_eq!(opencode["mcp"]["other"]["url"], json!("http://127.0.0.1:9/x"));

    let cursor = read_json(&repo.join(".cursor/mcp.json"));
    assert_eq!(cursor["mcpServers"]["engram"]["transportType"], json!("http"));

    // Re-running with a new URL updates in place (idempotent).
    let url2 = "http://127.0.0.1:18555/api/mcp";
    projects::augment_repo_configs(&repo, url2);
    let mcp = read_json(&repo.join(".mcp.json"));
    assert_eq!(mcp["mcpServers"]["engram"]["url"], json!(url2));
    assert_eq!(mcp["mcpServers"].as_object().unwrap().len(), 1);

    let _ = std::fs::remove_dir_all(&repo);
}
