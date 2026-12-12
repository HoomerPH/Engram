use app::http::handlers::mcp_setup::{app_files_info, harness_configs, parse_app_url, project_info};
use laravel::testing::prelude::*;

const URL: &str = "http://localhost:8000/api/mcp";

fn by_id<'a>(configs: &'a [serde_json::Value], id: &str) -> &'a serde_json::Value {
    configs
        .iter()
        .find(|config| config["id"] == id)
        .unwrap_or_else(|| panic!("missing harness config {id}"))
}

#[laravel::test]
async fn harness_configs_cover_all_supported_harnesses(app: Application) {
    let _ = app;
    let configs = harness_configs(URL);
    let ids: Vec<&str> = configs.iter().map(|c| c["id"].as_str().unwrap()).collect();

    for expected in [
        "opencode",
        "claude-code",
        "cursor",
        "vscode",
        "codex",
        "commandcode",
        "kilo",
        "hermes",
        "windsurf-devin",
        "zed",
        "claude-desktop",
        "kilo-vscode",
    ] {
        assert!(ids.contains(&expected), "missing {expected} in {ids:?}");
    }

    let codex = by_id(&configs, "codex");
    let snippet = codex["snippet"].as_str().unwrap();
    assert!(snippet.contains("[mcp_servers.engram]"), "{snippet}");
    assert!(snippet.contains(URL), "{snippet}");

    let desktop = by_id(&configs, "claude-desktop");
    assert_eq!(desktop["transport"], "Stdio bridge");
    assert!(
        desktop["snippet"].as_str().unwrap().contains("engram_mcp_bridge.py"),
        "{desktop}"
    );
}

#[laravel::test]
async fn harness_configs_use_the_given_url(app: Application) {
    let _ = app;
    let configs = harness_configs("https://example.test:9000/api/mcp");
    for config in &configs {
        let snippet = config["snippet"].as_str().unwrap_or_default();
        assert!(
            snippet.contains("example.test:9000"),
            "{} snippet does not use the given URL: {snippet}",
            config["id"]
        );
    }
}

#[laravel::test]
async fn parse_app_url_extracts_host_and_port(app: Application) {
    let _ = app;
    assert_eq!(parse_app_url("http://localhost:8000"), ("localhost".to_string(), 8000));
    assert_eq!(
        parse_app_url("http://127.0.0.1:18099"),
        ("127.0.0.1".to_string(), 18099)
    );
    assert_eq!(parse_app_url("http://127.0.0.1"), ("127.0.0.1".to_string(), 8000));
    assert_eq!(parse_app_url(""), ("127.0.0.1".to_string(), 8000));
    assert_eq!(parse_app_url("garbage"), ("127.0.0.1".to_string(), 8000));
}

#[laravel::test]
async fn project_info_reports_registry_without_secrets(app: Application) {
    let _ = app;
    let home = std::env::temp_dir().join(format!("engram-project-info-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    app::projects::register_project(&home, "alpha", None).unwrap();
    let info = project_info(&home, "alpha");
    assert_eq!(info["slug"], "alpha");
    assert!(
        info["registry_path"].as_str().unwrap().ends_with("registry.json"),
        "{info}"
    );
    assert_eq!(info["projects"][0]["slug"], "alpha");
    assert!(info["projects"][0]["port"].as_u64().unwrap() >= 18200, "{info}");
    let _ = std::fs::remove_dir_all(&home);
}

#[laravel::test]
async fn app_files_info_reports_paths_without_secrets(app: Application) {
    let _ = app;
    let home = std::env::temp_dir().join("engram-files-info-test");
    let vault = home.join("vault");
    let info = app_files_info(&home, &vault);
    assert!(
        info["home"].as_str().unwrap().ends_with("engram-files-info-test"),
        "{info}"
    );
    assert_eq!(info["database_exists"], false);
    assert!(info["vault_path"].as_str().unwrap().ends_with("/vault"), "{info}");
    assert!(info.get("APP_KEY").is_none(), "must never expose secrets: {info}");
}

#[laravel::test]
async fn mcp_setup_page_renders(app: Application) {
    app.get("/mcp-setup").await.assert_ok();
}
