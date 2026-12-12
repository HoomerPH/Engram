use std::path::PathBuf;

use laravel::console::{Console, command};

use crate::projects;

/// Register a project instance: allocate its permanent port,
/// create its central store, migrate its database, and point
/// the repo's harness configs at it.
#[command("project:init")]
async fn project_init(slug: String, #[arg(long)] repo: Option<String>, console: &mut Console) {
    let repo = repo
        .map(PathBuf::from)
        .or_else(|| std::env::current_dir().ok())
        .unwrap_or_else(|| PathBuf::from("."));
    let repo = match repo.canonicalize() {
        Ok(path) => path,
        Err(error) => {
            console.error(format!("repo path {} unusable: {error}", repo.display()));
            return;
        }
    };

    let home = projects::engram_home();
    let entry = match projects::register_project(&home, &slug, Some(&repo)) {
        Ok(entry) => entry,
        Err(error) => {
            console.error(error);
            return;
        }
    };

    let exe = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("engram"));
    let migrate_ok = std::process::Command::new(&exe)
        .arg("migrate")
        .envs(projects::instance_env(&home, &entry))
        .status()
        .map(|status| status.success())
        .unwrap_or(false);
    if !migrate_ok {
        let _ = projects::unregister_project(&home, &slug);
        console.error(format!("migration failed for '{slug}'; registration rolled back"));
        return;
    }

    let url = projects::mcp_url(entry.port);
    console.success(format!(
        "Registered project '{slug}' on port {} (store {})",
        entry.port,
        projects::instance_dir(&home, &slug).display()
    ));
    console.line(format!("MCP endpoint: {url}"));
    for line in projects::augment_repo_configs(&repo, &url) {
        console.line(format!("  {line}"));
    }
    console.line("Restart your agent harness in this repo to pick up the endpoint.");
}

/// List registered project instances (slug, port, repo).
#[command("project:list")]
async fn project_list(console: &mut Console) {
    let registry = projects::load_registry(&projects::engram_home());
    if registry.projects.is_empty() {
        console.line("No projects registered. Run: engram project:init <slug>");
        return;
    }
    for project in &registry.projects {
        let repo = project.repo_path.as_deref().unwrap_or("-");
        console.line(format!("{}  port {}  {}", project.slug, project.port, repo));
    }
}

/// Unregister a project instance. Its central store (vault and
/// database) is kept on disk, never deleted.
#[command("project:rm")]
async fn project_rm(slug: String, console: &mut Console) {
    let home = projects::engram_home();
    match projects::unregister_project(&home, &slug) {
        Ok(entry) => console.success(format!(
            "Unregistered '{slug}' (port {}). Store kept at {}",
            entry.port,
            projects::instance_dir(&home, &slug).display()
        )),
        Err(error) => console.error(error),
    }
}

/// Run a registered project's server in the foreground
/// (same binary, instance environment: its port, vault, DB).
#[command("project:serve")]
async fn project_serve(slug: String, console: &mut Console) {
    let home = projects::engram_home();
    let registry = projects::load_registry(&home);
    let Some(entry) = registry.projects.iter().find(|p| p.slug == slug) else {
        console.error(format!(
            "project '{slug}' is not registered; run: engram project:init {slug}"
        ));
        return;
    };
    console.line(format!(
        "Serving '{slug}' on http://127.0.0.1:{} (Ctrl-C to stop)",
        entry.port
    ));
    let exe = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("engram"));
    match std::process::Command::new(&exe)
        .envs(projects::instance_env(&home, entry))
        .status()
    {
        Ok(status) => {
            if !status.success() {
                console.error(format!("server exited with {status}"));
            }
        }
        Err(error) => console.error(format!("could not start server: {error}")),
    }
}
