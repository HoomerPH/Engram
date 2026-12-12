use std::collections::HashMap;
use std::error::Error;
use std::fs::OpenOptions;
#[cfg(windows)]
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde_json::Value;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, RunEvent, WindowEvent};
use tauri_plugin_autostart::ManagerExt as AutostartManagerExt;
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_updater::UpdaterExt;

// Supervisor state lives with the supervisor block below.

/// Where the server runs from (its working directory must contain
/// .env, public/, database/, resources/, storage/):
/// 1. ENGRAM_SERVER_DIR when set (dev/tests),
/// 2. the exe directory when it looks like a bundled layout
///    (public/build present, i.e. next to our copied resources),
/// 3. the dev repo app/ directory (CARGO_MANIFEST_DIR-relative).
fn server_home() -> PathBuf {
    if let Ok(dir) = std::env::var("ENGRAM_SERVER_DIR") {
        return PathBuf::from(dir);
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            // Dev builds also copy resources + the sidecar into
            // target/, so a bundled layout must not be under target/.
            let in_target_dir = dir.components().any(|c| c.as_os_str() == "target");
            if !in_target_dir
                && dir.join("public/build").exists()
                && dir.join("engram.exe").exists()
            {
                return dir.to_path_buf();
            }
        }
    }
    let dev = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("app");
    if dev.exists() {
        return dev;
    }
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|p| p.to_path_buf()))
        .unwrap_or_default()
}

fn sidecar_exe_path(home: &Path) -> PathBuf {
    let triple_name = if cfg!(target_os = "windows") {
        "engram-x86_64-pc-windows-msvc.exe"
    } else {
        "engram"
    };
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|p| p.to_path_buf()))
        .unwrap_or_default();
    for candidate in [
        exe_dir.join("engram.exe"),
        exe_dir.join(triple_name),
        home.join("engram.exe"),
        home.join(triple_name),
    ] {
        if candidate.exists() {
            return candidate;
        }
    }
    exe_dir.join("engram.exe")
}

fn default_vault(app: &AppHandle) -> PathBuf {
    if let Ok(vault) = std::env::var("ENGRAM_VAULT_PATH") {
        return PathBuf::from(vault);
    }
    app.path()
        .document_dir()
        .map(|docs| docs.join("EngramVault"))
        .unwrap_or_else(|_| {
            app.path()
                .app_data_dir()
                .map(|dir| dir.join("vault"))
                .unwrap_or_else(|_| PathBuf::from("vault"))
        })
}

fn ensure_vault(vault: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(vault.join("projects"))?;
    let welcome = vault.join("Welcome.md");
    if !welcome.exists() {
        std::fs::write(
            &welcome,
            "# Welcome\n\nThis markdown vault is Engram's source of truth for notes.\n\nStart with [[projects/Engram]].\n",
        )?;
    }
    let project = vault.join("projects/Engram.md");
    if !project.exists() {
        std::fs::write(
            &project,
            "# Engram\n\nBack to [[Welcome]]. Agent memories and taste rules live in the app, editable in the UI.\n",
        )?;
    }
    Ok(())
}

const BASE64: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn base64_encode(bytes: &[u8]) -> String {
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let b = [
            chunk[0],
            *chunk.get(1).unwrap_or(&0),
            *chunk.get(2).unwrap_or(&0),
        ];
        out.push(BASE64[(b[0] >> 2) as usize] as char);
        out.push(BASE64[(((b[0] & 0x3) << 4) | (b[1] >> 4)) as usize] as char);
        out.push(if chunk.len() > 1 {
            BASE64[(((b[1] & 0xf) << 2) | (b[2] >> 6)) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            BASE64[(b[2] & 0x3f) as usize] as char
        } else {
            '='
        });
    }
    out
}

fn random_app_key() -> String {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).expect("OS RNG must be available to generate APP_KEY");
    format!("base64:{}", base64_encode(&bytes))
}

/// Minimal production env file based on app/.env.example, with the
/// Engram-specific overrides (sqlite, generated key, vault path).
fn env_template(app_key: &str, vault: &Path) -> String {
    let vault_fwd = vault.to_string_lossy().replace('\\', "/");
    format!(
        "APP_NAME=Engram\nAPP_ENV=local\nAPP_KEY={app_key}\nAPP_DEBUG=false\nAPP_URL=http://127.0.0.1:8000\nSERVER_HOST=127.0.0.1\nSERVER_PORT=8000\nLOG_CHANNEL=stderr\nLOG_LEVEL=info\nDB_CONNECTION=sqlite\nDATABASE_URL=sqlite://storage/app/engram.sqlite?mode=rwc&journal_mode=wal&synchronous=normal&busy_timeout=5000\nDB_DATABASE=engram.db\nVAULT_PATH={vault_fwd}\nSESSION_DRIVER=database\nSESSION_LIFETIME=120\nSESSION_ENCRYPT=false\nSESSION_CONNECTION=\nSESSION_TABLE=sessions\nREDIS_URL=redis://127.0.0.1:6379\nREDIS_DB=0\nREDIS_CACHE_DB=1\nCACHE_STORE=database\nDB_CACHE_CONNECTION=\nDB_CACHE_TABLE=cache\nDB_CACHE_LOCK_CONNECTION=\nDB_CACHE_LOCK_TABLE=cache_locks\nQUEUE_CONNECTION=database\nDB_QUEUE_CONNECTION=\nDB_QUEUE_TABLE=jobs\nDB_QUEUE=default\nDB_QUEUE_FAILED_CONNECTION=\nDB_QUEUE_FAILED_TABLE=failed_jobs\nREDIS_QUEUE_CONNECTION=default\nREDIS_QUEUE=default\nBCRYPT_ROUNDS=12\nBROADCAST_CONNECTION=log\nREVERB_APP_ID=\nREVERB_APP_KEY=\nREVERB_APP_SECRET=\nREVERB_HOST=localhost\nREVERB_PORT=8080\nREVERB_SCHEME=http\nFILESYSTEM_DISK=local\nMAIL_MAILER=log\nMAIL_FROM_ADDRESS=hello@example.com\nMAIL_FROM_NAME=Engram\nINERTIA_SSR=false\n"
    )
}

/// Create storage dirs and (on first run) a generated env file.
/// Returns true when a fresh env file was generated.
fn ensure_server_home(app: &AppHandle, home: &Path) -> Result<bool, Box<dyn Error>> {
    std::fs::create_dir_all(home.join("storage/app"))?;
    std::fs::create_dir_all(home.join("storage/logs"))?;
    let env_path = home.join(".env");
    if env_path.exists() {
        return Ok(false);
    }
    let vault = default_vault(app);
    ensure_vault(&vault)?;
    let template = env_template(&random_app_key(), &vault);
    std::fs::write(&env_path, template)?;
    eprintln!(
        "[engram-desktop] first run: generated {} (vault: {})",
        env_path.display(),
        vault.display()
    );
    Ok(true)
}

// ---------------------------------------------------------------------------
// Project supervisor: one server process per registered project.
//
// The registry and central stores are owned by the server binary
// (project:init / project:rm). The supervisor reads the registry,
// spawns per-instance sidecars with instance env, restarts them
// with backoff, and reconciles whenever the registry changes.
// ---------------------------------------------------------------------------

fn engram_home() -> PathBuf {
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

fn fwd(path: &Path) -> String {
    let slashed = path.to_string_lossy().replace('\\', "/");
    slashed.strip_prefix("//?/").unwrap_or(&slashed).to_string()
}

#[derive(Clone, Debug)]
struct ProjectEntry {
    slug: String,
    port: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ProjectStatus {
    Running,
    Restarting,
    Down,
}

impl ProjectStatus {
    fn label(self) -> &'static str {
        match self {
            ProjectStatus::Running => "running",
            ProjectStatus::Restarting => "restarting",
            ProjectStatus::Down => "down",
        }
    }
}

struct ManagedProject {
    entry: ProjectEntry,
    child: Option<Child>,
    restarts: u32,
    next_attempt: Option<Instant>,
    intentional_stop: bool,
}

impl ManagedProject {
    fn status(&self) -> ProjectStatus {
        if self.child.is_some() {
            ProjectStatus::Running
        } else if self.next_attempt.is_some() {
            ProjectStatus::Restarting
        } else {
            ProjectStatus::Down
        }
    }
}

#[derive(Default)]
struct SupervisorInner {
    projects: HashMap<String, ManagedProject>,
    last_menu_signature: String,
    window_ready: bool,
}

struct Supervisor(Mutex<SupervisorInner>);

fn load_entries(home: &Path) -> Vec<ProjectEntry> {
    let Ok(content) = std::fs::read_to_string(home.join("registry.json")) else {
        return Vec::new();
    };
    let Ok(value) = serde_json::from_str::<Value>(&content) else {
        return Vec::new();
    };
    let Some(projects) = value.get("projects").and_then(Value::as_array) else {
        return Vec::new();
    };
    projects
        .iter()
        .filter_map(|item| {
            let slug = item.get("slug")?.as_str()?.to_string();
            let port = u16::try_from(item.get("port")?.as_u64()?).ok()?;
            Some(ProjectEntry { slug, port })
        })
        .collect()
}

fn instance_dir(home: &Path, slug: &str) -> PathBuf {
    home.join("projects").join(slug)
}

/// Mirror of the server binary instance_env: process env beats
/// the bundled .env, so each instance gets its own port, vault
/// and database while sharing the server home (assets, APP_KEY).
fn instance_env(home: &Path, entry: &ProjectEntry) -> Vec<(String, String)> {
    let dir = instance_dir(home, &entry.slug);
    let db = fwd(&dir.join("engram.sqlite"));
    vec![
        ("ENGRAM_HOME".to_string(), fwd(home)),
        ("ENGRAM_SLUG".to_string(), entry.slug.clone()),
        ("SERVER_HOST".to_string(), "127.0.0.1".to_string()),
        ("SERVER_PORT".to_string(), entry.port.to_string()),
        (
            "APP_URL".to_string(),
            format!("http://127.0.0.1:{}", entry.port),
        ),
        ("VAULT_PATH".to_string(), fwd(&dir.join("vault"))),
        ("DB_DATABASE".to_string(), db.clone()),
        (
            "DATABASE_URL".to_string(),
            format!("sqlite://{db}?mode=rwc&journal_mode=wal&synchronous=normal&busy_timeout=5000"),
        ),
    ]
}

/// Windows: spawn console-subsystem children without a console window.
/// The server binary is a console app; from this GUI parent each spawn
/// would otherwise pop a terminal (and closing it kills the server,
/// which the supervisor then restarts - terminal loop).
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn backoff_delay(restarts: u32) -> Duration {
    let shift = restarts.min(6);
    Duration::from_secs(1u64 << shift).min(Duration::from_secs(60))
}

fn run_sidecar_once(
    server_home_path: &Path,
    home: &Path,
    args: &[String],
    envs: Vec<(String, String)>,
) -> bool {
    let exe = sidecar_exe_path(server_home_path);
    let mut command = Command::new(&exe);
    command
        .args(args)
        .current_dir(server_home_path)
        .env("ENGRAM_HOME", fwd(home))
        .envs(envs);
    #[cfg(windows)]
    command.creation_flags(CREATE_NO_WINDOW);
    match command.status() {
        Ok(status) => status.success(),
        Err(error) => {
            eprintln!("[engram-desktop] could not run {}: {error}", exe.display());
            false
        }
    }
}

fn spawn_project(server_home_path: &Path, home: &Path, managed: &mut ManagedProject) {
    let entry = managed.entry.clone();
    let dir = instance_dir(home, &entry.slug);
    let db = dir.join("engram.sqlite");
    if !db.exists() {
        let migrated = run_sidecar_once(
            server_home_path,
            home,
            &["migrate".to_string()],
            instance_env(home, &entry),
        );
        if !migrated {
            eprintln!(
                "[engram-desktop] migration failed for {}; will retry",
                entry.slug
            );
            managed.next_attempt = Some(Instant::now() + backoff_delay(managed.restarts + 1));
            return;
        }
    }
    if let Err(error) = std::fs::create_dir_all(dir.join("vault")) {
        eprintln!(
            "[engram-desktop] could not create {}: {error}",
            dir.display()
        );
        managed.next_attempt = Some(Instant::now() + backoff_delay(managed.restarts + 1));
        return;
    }
    let log_path = dir.join("server.log");
    let stdout = OpenOptions::new().create(true).append(true).open(&log_path);
    let stderr = OpenOptions::new().create(true).append(true).open(&log_path);
    let (Ok(stdout), Ok(stderr)) = (stdout, stderr) else {
        eprintln!(
            "[engram-desktop] could not open {} for logs",
            log_path.display()
        );
        managed.next_attempt = Some(Instant::now() + backoff_delay(managed.restarts + 1));
        return;
    };
    let exe = sidecar_exe_path(server_home_path);
    let mut spawn_command = Command::new(&exe);
    spawn_command
        .current_dir(server_home_path)
        .envs(instance_env(home, &entry))
        .stdin(Stdio::null())
        .stdout(Stdio::from(stdout))
        .stderr(Stdio::from(stderr));
    #[cfg(windows)]
    spawn_command.creation_flags(CREATE_NO_WINDOW);
    let spawned = spawn_command.spawn();
    match spawned {
        Ok(child) => {
            eprintln!(
                "[engram-desktop] {} serving on http://127.0.0.1:{}",
                entry.slug, entry.port
            );
            managed.child = Some(child);
            managed.next_attempt = None;
        }
        Err(error) => {
            eprintln!("[engram-desktop] could not spawn {}: {error}", entry.slug);
            managed.next_attempt = Some(Instant::now() + backoff_delay(managed.restarts + 1));
        }
    }
}

fn stop_managed(managed: &mut ManagedProject) {
    managed.intentional_stop = true;
    if let Some(mut child) = managed.child.take() {
        let _ = child.kill();
        let _ = child.wait();
    }
}

fn slugify(text: &str) -> String {
    let mut out = String::new();
    let mut dash = false;
    for ch in text.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            dash = false;
        } else if !dash && !out.is_empty() {
            out.push('-');
            dash = true;
        }
    }
    out.trim_matches('-').to_string()
}

fn start_hidden() -> bool {
    std::env::args().any(|arg| arg == "--hidden")
}

fn navigate_to(app: &AppHandle, port: u16) {
    if let Some(window) = app.get_webview_window("main") {
        if let Ok(url) = tauri::Url::parse(&format!("http://127.0.0.1:{port}")) {
            let _ = window.navigate(url);
        }
        if !start_hidden() {
            let _ = window.show();
            let _ = window.set_focus();
        }
    }
}

fn build_tray_menu(
    app: &AppHandle,
    snapshot: &[(String, u16, ProjectStatus)],
    autostart_enabled: bool,
) -> Result<Menu<tauri::Wry>, Box<dyn Error>> {
    let menu = Menu::new(app)?;
    let header = MenuItem::with_id(
        app,
        "projects-header",
        "Engram Projects",
        false,
        None::<&str>,
    )?;
    menu.append(&header)?;
    if snapshot.is_empty() {
        let empty = MenuItem::with_id(
            app,
            "projects-empty",
            "No projects registered - use Register Project below",
            false,
            None::<&str>,
        )?;
        menu.append(&empty)?;
    } else {
        for (slug, port, status) in snapshot {
            let label = format!("{slug} ({}, port {port})", status.label());
            let item = MenuItem::with_id(
                app,
                format!("project:open:{slug}"),
                label,
                true,
                None::<&str>,
            )?;
            menu.append(&item)?;
        }
    }
    menu.append(&PredefinedMenuItem::separator(app)?)?;
    let register = MenuItem::with_id(
        app,
        "register-project",
        "Register Project...",
        true,
        None::<&str>,
    )?;
    menu.append(&register)?;
    for (slug, _, _) in snapshot {
        let remove = MenuItem::with_id(
            app,
            format!("project:unregister:{slug}"),
            format!("Unregister {slug}..."),
            true,
            None::<&str>,
        )?;
        menu.append(&remove)?;
    }
    menu.append(&PredefinedMenuItem::separator(app)?)?;
    let autostart = CheckMenuItem::with_id(
        app,
        "autostart",
        "Start on Login",
        true,
        autostart_enabled,
        None::<&str>,
    )?;
    menu.append(&autostart)?;
    menu.append(&PredefinedMenuItem::separator(app)?)?;
    let quit = MenuItem::with_id(app, "quit", "Quit Engram", true, None::<&str>)?;
    menu.append(&quit)?;
    Ok(menu)
}

fn supervisor_tick(app: &AppHandle) {
    let Some(state) = app.try_state::<Supervisor>() else {
        return;
    };
    let server_home_path = server_home();
    let home = engram_home();
    let entries = load_entries(&home);

    let mut navigate_port: Option<u16> = None;
    let mut snapshot: Vec<(String, u16, ProjectStatus)> = Vec::new();
    let mut signature = String::new();
    let menu_changed = {
        let Ok(mut inner) = state.0.lock() else {
            return;
        };
        let slugs: Vec<String> = entries.iter().map(|entry| entry.slug.clone()).collect();
        inner.projects.retain(|slug, managed| {
            if slugs.contains(slug) {
                true
            } else {
                eprintln!("[engram-desktop] {slug} unregistered; stopping its server");
                stop_managed(managed);
                false
            }
        });
        for entry in &entries {
            match inner.projects.get_mut(&entry.slug) {
                None => {
                    let mut managed = ManagedProject {
                        entry: entry.clone(),
                        child: None,
                        restarts: 0,
                        next_attempt: None,
                        intentional_stop: false,
                    };
                    spawn_project(&server_home_path, &home, &mut managed);
                    inner.projects.insert(entry.slug.clone(), managed);
                }
                Some(managed) => {
                    if managed.entry.port != entry.port {
                        stop_managed(managed);
                        managed.entry = entry.clone();
                        managed.restarts = 0;
                        managed.next_attempt = None;
                        spawn_project(&server_home_path, &home, managed);
                    } else {
                        let exited = match managed.child.as_mut() {
                            Some(child) => matches!(child.try_wait(), Ok(Some(_)) | Err(_)),
                            None => false,
                        };
                        if exited {
                            managed.child = None;
                            if managed.intentional_stop {
                                managed.intentional_stop = false;
                            } else {
                                managed.restarts += 1;
                                managed.next_attempt =
                                    Some(Instant::now() + backoff_delay(managed.restarts));
                                eprintln!(
                                    "[engram-desktop] {} exited; restart #{} in {:?}",
                                    managed.entry.slug,
                                    managed.restarts,
                                    backoff_delay(managed.restarts)
                                );
                            }
                        }
                        if managed.child.is_none() {
                            let due = managed
                                .next_attempt
                                .map(|at| Instant::now() >= at)
                                .unwrap_or(true);
                            if due {
                                spawn_project(&server_home_path, &home, managed);
                            }
                        }
                    }
                }
            }
        }
        if !inner.window_ready {
            if let Some(first) = entries.first() {
                navigate_port = Some(first.port);
                inner.window_ready = true;
            }
        }
        let mut keys: Vec<&String> = inner.projects.keys().collect();
        keys.sort();
        for slug in keys {
            let managed = &inner.projects[slug];
            let status = managed.status();
            signature.push_str(&format!(
                "{}:{}:{:?}:{};",
                slug, managed.entry.port, status, managed.restarts
            ));
            snapshot.push((slug.clone(), managed.entry.port, status));
        }
        let changed = inner.last_menu_signature != signature;
        inner.last_menu_signature = signature;
        changed
    };

    if let Some(port) = navigate_port {
        navigate_to(app, port);
    }
    if menu_changed {
        let enabled = app.autolaunch().is_enabled().unwrap_or(false);
        if let Ok(menu) = build_tray_menu(app, &snapshot, enabled) {
            if let Some(tray) = app.tray_by_id("main") {
                let _ = tray.set_menu(Some(menu));
            }
        }
    }
}

fn stop_all_projects(app: &AppHandle) {
    if let Some(state) = app.try_state::<Supervisor>() {
        if let Ok(mut inner) = state.0.lock() {
            for managed in inner.projects.values_mut() {
                stop_managed(managed);
            }
        }
    }
}

fn show_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.set_focus();
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _argv, _cwd| {
            show_window(app);
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec!["--hidden"]),
        ))
        .plugin(tauri_plugin_updater::Builder::new().build())
        .on_window_event(|window, event| {
            // Closing the window hides it; the server keeps running in
            // the tray so agents can still reach MCP. Quit from the tray.
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .setup(|app| {
            let handle = app.handle().clone();
            let home = server_home();
            let _ = ensure_server_home(&handle, &home)?;
            app.manage(Supervisor(Mutex::new(SupervisorInner::default())));

            let tray_icon = app.default_window_icon().cloned();
            let initial: Vec<(String, u16, ProjectStatus)> = load_entries(&engram_home())
                .iter()
                .map(|entry| (entry.slug.clone(), entry.port, ProjectStatus::Down))
                .collect();
            let autostart_enabled = handle.autolaunch().is_enabled().unwrap_or(false);
            let menu = build_tray_menu(&handle, &initial, autostart_enabled)?;
            let mut tray_builder = TrayIconBuilder::with_id("main")
                .menu(&menu)
                .tooltip("Engram — local memory")
                .on_menu_event(move |app, event| {
                    let id = event.id().as_ref();
                    if id == "quit" {
                        app.exit(0);
                    } else if id == "autostart" {
                        let manager = app.autolaunch();
                        let enabled = manager.is_enabled().unwrap_or(false);
                        match if enabled { manager.disable() } else { manager.enable() } {
                            Ok(()) => {
                                eprintln!("[engram-desktop] autostart {}", if enabled { "disabled" } else { "enabled" });
                                if let Some(state) = app.try_state::<Supervisor>() {
                                    if let Ok(mut inner) = state.0.lock() {
                                        inner.last_menu_signature.clear();
                                    }
                                }
                                supervisor_tick(app);
                            }
                            Err(error) => eprintln!("[engram-desktop] autostart toggle failed: {error}"),
                        }
                    } else if id == "register-project" {
                        let app_handle = app.clone();
                        app_handle
                            .dialog()
                            .file()
                            .set_title("Choose Project Repo Folder")
                            .pick_folder(move |picked| {
                                if let Some(picked) = picked {
                                    if let Ok(repo) = picked.into_path() {
                                        let name = repo
                                            .file_name()
                                            .map(|n| n.to_string_lossy().to_string())
                                            .unwrap_or_else(|| "project".to_string());
                                        let slug = slugify(&name);
                                        let slug = if slug.is_empty() { "project".to_string() } else { slug };
                                        let home = server_home();
                                        let engram = engram_home();
                                        let repo_arg = format!("--repo={}", repo.display());
                                        std::thread::spawn(move || {
                                            let args: Vec<String> =
                                                vec!["project:init".to_string(), slug, repo_arg];
                                            let ok = run_sidecar_once(&home, &engram, &args, Vec::new());
                                            eprintln!("[engram-desktop] project register finished: {ok}");
                                        });
                                    }
                                }
                            });
                    } else if let Some(slug) = id.strip_prefix("project:open:") {
                        let slug = slug.to_string();
                        let mut port_found: Option<u16> = None;
                        if let Some(state) = app.try_state::<Supervisor>() {
                            if let Ok(mut inner) = state.0.lock() {
                                if let Some(managed) = inner.projects.get_mut(&slug) {
                                    port_found = Some(managed.entry.port);
                                    if managed.child.is_none() {
                                        managed.next_attempt = Some(Instant::now());
                                    }
                                }
                            }
                        }
                        if let Some(port) = port_found {
                            navigate_to(app, port);
                        }
                    } else if let Some(slug) = id.strip_prefix("project:unregister:") {
                        let slug = slug.to_string();
                        let home = server_home();
                        let engram = engram_home();
                        std::thread::spawn(move || {
                            let args: Vec<String> = vec!["project:rm".to_string(), slug];
                            let ok = run_sidecar_once(&home, &engram, &args, Vec::new());
                            eprintln!("[engram-desktop] project unregister finished: {ok}");
                        });
                    }
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
                        show_window(tray.app_handle());
                    }
                });
            if let Some(icon) = tray_icon {
                tray_builder = tray_builder.icon(icon);
            }
            tray_builder.build(app)?;

            let tick_handle = handle.clone();
            std::thread::spawn(move || loop {
                supervisor_tick(&tick_handle);
                std::thread::sleep(Duration::from_secs(1));
            });

            let start_hidden = std::env::args().any(|arg| arg == "--hidden");
            if start_hidden {
                eprintln!("[engram-desktop] started hidden (autostart); use the tray icon to open");
            } else {
                show_window(&handle);
            }

            let updater_app = handle.clone();
            tauri::async_runtime::spawn(async move {
                match updater_app.updater() {
                    Ok(updater) => match updater.check().await {
                        Ok(Some(update)) => eprintln!("[engram-desktop] update available: {} (automatic install UI is not wired yet)", update.version),
                        Ok(None) => eprintln!("[engram-desktop] no update available"),
                        Err(error) => eprintln!("[engram-desktop] update check failed: {error}"),
                    },
                    Err(error) => eprintln!("[engram-desktop] updater unavailable: {error}"),
                }
            });

            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while building Engram desktop");

    app.run(|app_handle, event| {
        if let RunEvent::Exit = event {
            stop_all_projects(app_handle);
        }
    });
}
