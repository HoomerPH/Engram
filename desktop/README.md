# Engram Desktop (Tauri)

A Tauri v2 shell around the Engram server. The Rust server binary
(`engram`) runs as a **sidecar process**; the Tauri window loads the
normal web UI from `http://127.0.0.1:8000` once the sidecar is accepting
connections. MCP endpoints therefore work exactly as in the browser setup.

## Layout

    desktop/
    |-- dist/index.html          placeholder that forwards to the sidecar server (bundled mode)
    `-- src-tauri/               Tauri app (Rust)
        |-- src/lib.rs           spawns sidecar, polls :8000, kills it on exit
        |-- binaries/            sidecar binary (gitignored build artifact)
        `-- icons/

## Run (dev)

    # 1. Build the server binary
    cd app
    cargo build

    # 2. Stage it as the sidecar for this target triple
    copy target\debug\engram.exe ..\desktop\src-tauri\binaries\engram-x86_64-pc-windows-msvc.exe

    # 3. Build/run the shell (its debug dir also needs the sidecar next
    #    to the shell exe; repeat this copy after rebuilding the shell)
    cd ..\desktop\src-tauri
    cargo build
    copy target\debug\engram-x86_64-pc-windows-msvc.exe target\debug\
    cargo run

The sidecar starts with working directory `app/`, so it picks up
`app/.env` (database, vault path, APP_KEY) exactly as `cargo run` does.
Closing the window exits the app and terminates the sidecar.

## Installed layout & portability

Installed (per-user) the server home is the install dir
(`%LOCALAPPDATA%\Engram` on Windows): bundled `public/`, `database/`,
`resources/` sit next to the exes, while generated `.env` (random
APP_KEY, sqlite DATABASE_URL, SERVER_HOST/SERVER_PORT/APP_URL,
VAULT_PATH), `storage/` (SQLite DB + logs), and the vault (default
`Documents\EngramVault`) are created on first run and persist across
upgrades. The endpoint port is configurable in-app on the MCP Setup
page (writes SERVER_PORT to `.env`, effective on restart; the shell
reads it back at launch). The MCP Setup page also lists every path,
and the `app_info` MCP tool returns them to agents.

## Installer (built & install-tested)

    cargo install tauri-cli --version "^2.0"
    cd app && cargo build --release
    copy target\release\engram.exe ..\desktop\src-tauri\binaries\engram-x86_64-pc-windows-msvc.exe
    cd ..\desktop\src-tauri
    cargo tauri build

Produces `target/release/bundle/nsis/Engram_0.1.0_x64-setup.exe` (~13 MB).
The bundle ships the server's runtime files (public/build, database/,
resources/views) next to the sidecar. On first run the shell generates
.env (random APP_KEY, sqlite DATABASE_URL, vault path) in the install
dir, creates the vault (default Documents/EngramVault, or
$ENGRAM_VAULT_PATH), and runs migrations before serving. Closing the
window hides it to the tray (server stays up for MCP); quit from the
tray menu. Uninstall removes app files but leaves runtime data
(.env, storage/) in place.

## Deliberately deferred

- Vault switching: tray "Choose Vault…" opens a folder picker, rewrites
  VAULT_PATH in the generated .env, and restarts the sidecar (default
  vault is Documents/EngramVault; override via ENGRAM_VAULT_PATH).
  The native dialog/menu clicks are manual-only; the underlying
  stop/rewrite/respawn primitives are exercised on every launch.
- Start-on-login toggle lives in the tray menu (launches with
  --hidden); the registry effect of toggling it is likewise manual.
- Updater: keypair generated (private key in desktop/.tauri/, gitignored;
  set TAURI_SIGNING_PRIVATE_KEY[_PATH] in CI). Startup check is wired
  and logs availability; it needs a real endpoint at
  updates.engram.example replaced in tauri.conf, plus download UI.
- Code signing: scripts/sign.ps1 signs setup + both exes with
  ENGRAM_SIGNING_THUMBPRINT (tested end-to-end with a self-signed cert;
  public trust needs a purchased OV/EV certificate).
- macOS/Linux builds run in CI (.github/workflows/desktop-build.yml:
  windows/ubuntu/macos matrix) — not buildable on this Windows host.
- Tray quit is implemented but not automatable in tests (native menu).
- macOS/Linux icons and targets (Windows/NSIS first).
