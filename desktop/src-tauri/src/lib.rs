use std::error::Error;
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, RunEvent, WindowEvent};
use tauri_plugin_autostart::ManagerExt as AutostartManagerExt;
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_shell::{ShellExt, process::{CommandChild, CommandEvent}};
use tauri_plugin_updater::UpdaterExt;

struct EngramSidecar(Mutex<Option<CommandChild>>);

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
            if !in_target_dir && dir.join("public/build").exists() && dir.join("engram.exe").exists() {
                return dir.to_path_buf();
            }
        }
    }
    let dev = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..").join("app");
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
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        out.push(BASE64[(b[0] >> 2) as usize] as char);
        out.push(BASE64[(((b[0] & 0x3) << 4) | (b[1] >> 4)) as usize] as char);
        out.push(if chunk.len() > 1 { BASE64[(((b[1] & 0xf) << 2) | (b[2] >> 6)) as usize] as char } else { '=' });
        out.push(if chunk.len() > 2 { BASE64[(b[2] & 0x3f) as usize] as char } else { '=' });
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
    eprintln!("[engram-desktop] first run: generated {} (vault: {})", env_path.display(), vault.display());
    Ok(true)
}

/// Run the sidecar migrate command when the database cannot exist yet
/// (fresh env file, or no sqlite file on disk).
fn ensure_migrated(home: &Path, generated: bool) {
    let db = home.join("storage/app/engram.sqlite");
    if !generated && db.exists() {
        return;
    }
    let exe = sidecar_exe_path(home);
    eprintln!("[engram-desktop] running migrations ({})", exe.display());
    match std::process::Command::new(&exe).arg("migrate").current_dir(home).output() {
        Ok(output) => {
            eprint!("[engram] {}", String::from_utf8_lossy(&output.stdout));
            eprint!("[engram] {}", String::from_utf8_lossy(&output.stderr));
            if !output.status.success() {
                eprintln!("[engram-desktop] migrate failed with status {}; server start will likely fail", output.status);
            }
        }
        Err(error) => eprintln!("[engram-desktop] could not run migrate: {error}"),
    }
}

/// Endpoint from the server-home env file: SERVER_HOST/SERVER_PORT
/// win, then APP_URL host/port, then 127.0.0.1:8000.
fn configured_endpoint(home: &Path) -> (String, u16) {
    let mut host = "127.0.0.1".to_string();
    let mut port: u16 = 8000;
    let mut saw_host = false;
    let mut saw_port = false;
    let mut app_url_host: Option<String> = None;
    let mut app_url_port: Option<u16> = None;
    if let Ok(content) = std::fs::read_to_string(home.join(".env")) {
        for line in content.lines() {
            if let Some(value) = line.strip_prefix("SERVER_HOST=") {
                if !value.trim().is_empty() {
                    host = value.trim().to_string();
                    saw_host = true;
                }
            } else if let Some(value) = line.strip_prefix("SERVER_PORT=") {
                if let Ok(parsed) = value.trim().parse::<u16>() {
                    if parsed > 0 {
                        port = parsed;
                        saw_port = true;
                    }
                }
            } else if let Some(value) = line.strip_prefix("APP_URL=") {
                let authority = value.trim().split("://").nth(1).unwrap_or("").split('/').next().unwrap_or("");
                if let Some((h, p)) = authority.rsplit_once(':') {
                    if let Ok(parsed) = p.parse::<u16>() {
                        app_url_host = Some(h.to_string());
                        app_url_port = Some(parsed);
                    }
                } else if !authority.is_empty() {
                    app_url_host = Some(authority.to_string());
                }
            }
        }
    }
    if !saw_host {
        if let Some(h) = app_url_host {
            host = h;
        }
    }
    if !saw_port {
        if let Some(p) = app_url_port {
            port = p;
        }
    }
    (host, port)
}

/// Poll until the sidecar accepts TCP connections on host:port.
fn wait_for_server(host: &str, port: u16) -> bool {
    for _ in 0..60 {
        if TcpStream::connect((host, port)).is_ok() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(500));
    }
    false
}

fn spawn_sidecar(app: &AppHandle, home: &Path) -> Result<(), Box<dyn Error>> {
    let shell = app.shell();
    let (mut rx, child) = shell
        .sidecar("engram")
        .map_err(|e| Box::<dyn Error>::from(e.to_string()))?
        .current_dir(home)
        .spawn()
        .map_err(|e| Box::<dyn Error>::from(e.to_string()))?;

    tauri::async_runtime::spawn(async move {
        while let Some(event) = rx.recv().await {
            match event {
                CommandEvent::Stdout(bytes) => {
                    eprint!("[engram] {}", String::from_utf8_lossy(&bytes))
                }
                CommandEvent::Stderr(bytes) => {
                    eprint!("[engram] {}", String::from_utf8_lossy(&bytes))
                }
                CommandEvent::Terminated(payload) => {
                    eprintln!("[engram] sidecar exited: {:?}", payload.code);
                }
                _ => {}
            }
        }
    });

    if let Some(state) = app.try_state::<EngramSidecar>() {
        let mut slot = state.0.lock().map_err(|_| Box::<dyn Error>::from("sidecar state lock poisoned"))?;
        *slot = Some(child);
    }
    Ok(())
}

fn stop_sidecar(app: &AppHandle) {
    if let Some(state) = app.try_state::<EngramSidecar>() {
        if let Ok(mut slot) = state.0.lock() {
            if let Some(child) = slot.take() {
                let _ = child.kill();
            }
        }
    }
}

fn update_env_vault_path(home: &Path, vault: &Path) -> std::io::Result<()> {
    let env_path = home.join(".env");
    let vault_fwd = vault.to_string_lossy().replace('\\', "/");
    let existing = std::fs::read_to_string(&env_path).unwrap_or_default();
    let mut found = false;
    let mut lines: Vec<String> = Vec::new();
    for line in existing.lines() {
        if let Some(rest) = line.strip_prefix("VAULT_PATH=") {
            let _ = rest;
            lines.push(format!("VAULT_PATH={vault_fwd}"));
            found = true;
        } else {
            lines.push(line.to_string());
        }
    }
    if !found {
        lines.push(format!("VAULT_PATH={vault_fwd}"));
    }
    std::fs::write(&env_path, lines.join("\n") + "\n")
}

/// Point the server at a different vault: stop the sidecar, rewrite
/// VAULT_PATH in the home env file, seed the new vault if needed,
/// respawn, and surface the window once it answers.
fn switch_vault(app: &AppHandle, new_vault: PathBuf) {
    let home = server_home();
    eprintln!("[engram-desktop] switching vault to {}", new_vault.display());
    stop_sidecar(app);
    std::thread::sleep(Duration::from_millis(500));
    if let Err(error) = ensure_vault(&new_vault) {
        eprintln!("[engram-desktop] could not prepare vault {}: {error}", new_vault.display());
    }
    if let Err(error) = update_env_vault_path(&home, &new_vault) {
        eprintln!("[engram-desktop] could not update VAULT_PATH in {}.env: {error}", home.display());
    }
    match spawn_sidecar(app, &home) {
        Ok(()) => {
            let (host, port) = configured_endpoint(&home);
            if wait_for_server(&host, port) {
                eprintln!("[engram-desktop] server restarted on new vault at http://{host}:{port}");
            } else {
                eprintln!("[engram-desktop] server did not answer after vault switch");
            }
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.navigate(tauri::Url::parse(&format!("http://{host}:{port}")).expect("valid URL"));
            }
            show_window(app);
        }
        Err(error) => eprintln!("[engram-desktop] could not restart server on new vault: {error}"),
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
        .plugin(tauri_plugin_shell::init())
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
            let generated = ensure_server_home(&handle, &home)?;
            ensure_migrated(&home, generated);

            let tray_icon = app.default_window_icon().cloned();
            let open_item = MenuItem::with_id(app, "open", "Open Engram", true, None::<&str>)?;
            let vault_item = MenuItem::with_id(app, "choose-vault", "Choose Vault…", true, None::<&str>)?;
            let autostart_item = CheckMenuItem::with_id(
                app,
                "autostart",
                "Start on Login",
                true,
                handle.autolaunch().is_enabled().unwrap_or(false),
                None::<&str>,
            )?;
            let quit_item = MenuItem::with_id(app, "quit", "Quit Engram", true, None::<&str>)?;
            let menu = Menu::with_items(
                app,
                &[&open_item, &vault_item, &autostart_item, &PredefinedMenuItem::separator(app)?, &quit_item],
            )?;
            let autostart_for_menu = autostart_item.clone();
            let mut tray_builder = TrayIconBuilder::with_id("main")
                .menu(&menu)
                .tooltip("Engram — local memory")
                .on_menu_event(move |app, event| match event.id().as_ref() {
                    "open" => show_window(app),
                    "quit" => app.exit(0),
                    "autostart" => {
                        let manager = app.autolaunch();
                        let enabled = manager.is_enabled().unwrap_or(false);
                        let result = if enabled { manager.disable() } else { manager.enable() };
                        match result {
                            Ok(()) => {
                                let _ = autostart_for_menu.set_checked(!enabled);
                                eprintln!("[engram-desktop] autostart {}", if enabled { "disabled" } else { "enabled" });
                            }
                            Err(error) => eprintln!("[engram-desktop] autostart toggle failed: {error}"),
                        }
                    }
                    "choose-vault" => {
                        let handle = app.clone();
                        handle
                            .dialog()
                            .file()
                            .set_title("Choose Engram Vault Folder")
                            .pick_folder(move |picked| {
                                if let Some(picked) = picked {
                                    match picked.into_path() {
                                        Ok(vault) => switch_vault(&handle, vault),
                                        Err(error) => eprintln!("[engram-desktop] invalid vault folder picked: {error}"),
                                    }
                                }
                            });
                    }
                    _ => {}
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

            app.manage(EngramSidecar(Mutex::new(None)));
            spawn_sidecar(app.handle(), &home)?;

            let (host, port) = configured_endpoint(&home);
            if wait_for_server(&host, port) {
                eprintln!("[engram-desktop] server is up at http://{host}:{port} (home: {})", home.display());
            } else {
                eprintln!("[engram-desktop] server did not answer within 30s; showing window anyway");
            }

            if let Some(window) = app.get_webview_window("main") {
                let _ = window.navigate(tauri::Url::parse(&format!("http://{host}:{port}")).expect("valid URL"));
            }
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
            if let Some(state) = app_handle.try_state::<EngramSidecar>() {
                if let Ok(mut guard) = state.0.lock() {
                    if let Some(child) = guard.take() {
                        let _ = child.kill();
                    }
                }
            }
        }
    });
}
