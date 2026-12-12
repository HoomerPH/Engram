# Engram

A local-first memory substrate shared by humans and AI agents: a markdown
vault you own, a memory graph, and a taste profile that learns how you like
things done - with your approval before any of it reaches an agent.

[![Engram launch film](engram-living-screencast/poster.jpg)](engram-living-screencast/engram-living-screencast.mp4)

Watch the launch film: write a note, the agent remembers over MCP, taste is
proposed and waits for your approval.

## Features

- **Notes you own** - plain markdown in a vault: wikilinks, tags, backlinks, a
  graph view, command palette (Ctrl+K), themes, and Trash with restore.
- **Memory graph** - entities, observations and relations that agents read and
  write over MCP, with hybrid keyword + graph search (embeddings optional).
- **Taste loop** - agents propose preferences learned from your corrections;
  confidence is scored deterministically, proposals wait as *pending* until
  you approve them, and only approved rules are injected into agent sessions.
- **20 MCP tools** - context packing, memory search/read/write/forget,
  per-fact deletion, taste propose/approve/reject/delete, note CRUD, inbox
  review, vault indexing and export.
- **Safe deletion** - agents can trash notes (restorable) and delete obsolete
  memories or rules; permanent purge stays human-only in the Trash UI.
- **One instance per project** - every repo gets its own port, vault and
  database, so nothing bleeds across projects.

## How it works

- The **markdown vault is the source of truth for notes**; SQLite holds the
  index, the memory graph, taste rules and episodes.
- **One instance per project**: `project:init <slug>` allocates a permanent
  port in `~/.engram/registry.json` and creates
  `~/.engram/projects/<slug>/` (vault + database). The desktop tray app is a
  supervisor: it starts every registered project at login and restarts any
  that crash.
- **Agents connect per repo**: init writes that repo's harness MCP configs
  (creating `.mcp.json`, merging files that already exist). There is no
  global config and no global instance - a repo with no config simply has
  no Engram tools.

## Install

1. Download `Engram_0.1.0_x64-setup.exe` from
   [GitHub Releases](https://github.com/HoomerPH/Engram/releases) and run it
   (Windows). The installer is currently unsigned - see Status below.
2. Launch Engram and use **Register Project...** in the tray to pick a repo
   folder (or run the CLI form below inside the repo).
3. Restart your agent harness in that repo and ask it to call `context` -
   your taste rules and relevant memories are in the reply.

Headless / CLI equivalent (also how dev works):

```bash
engram project:init my-project            # installed server binary
cargo run -- project:init my-project      # from app/ in a dev checkout
cargo run -- project:serve my-project     # foreground server, no tray
cargo run -- project:list                 # registered projects and ports
cargo run -- project:rm my-project        # unregister (store kept, never deleted)
```

Old global harness installs? Remove them (per-repo configs are untouched):

```bash
python scripts/mcp_setup.py --clean-globals
```

Full guide: [docs/MCP-SETUP.md](docs/MCP-SETUP.md).

## Supported agent harnesses

One instance per repo, configured in that repo. Global-only clients reach
whichever single instance their snippet points at (use with intent).

| Harness | Transport | Per-repo config |
| --- | --- | --- |
| OpenCode | HTTP | `opencode.json` |
| Claude Code | HTTP | `.mcp.json` |
| Cursor | HTTP | `.cursor/mcp.json` |
| VS Code (Copilot) | HTTP | `.vscode/mcp.json` |
| Codex | HTTP | `.codex/config.toml` (trusted projects) |
| CommandCode | HTTP | `.mcp.json` |
| Kilo CLI | HTTP | `kilo.json` |
| Kilo Code (VS Code, legacy) | stdio bridge | global storage (global-only) |
| Claude Desktop | stdio bridge | global config (global-only) |
| Windsurf / Devin | HTTP | global config (global-only) |
| Zed | HTTP | global settings (global-only) |
| Hermes | HTTP | global config (global-only) |

## Privacy and local-first

- Binds `127.0.0.1` only. No accounts, no cloud, no telemetry, no auth to configure.
- Everything is plain files on this machine: vault markdown, the SQLite
  database, and the registry. The MCP Setup page and the `app_info` tool list
  exact paths (never secrets), so filesystem-capable agents can inspect them.
- Embeddings are optional: point `EMBEDDING_API_URL` at a localhost model
  runtime, or run fully offline on keyword + graph search.
- Fonts bundled, no CDN at runtime.

## Develop

Stack: Laravel Rust 0.3 (Axum + Tokio), Inertia + React + TypeScript,
SQLite, Tauri 2 desktop shell in `desktop/`.

```bash
cd app
cp .env.example .env
cargo run -- key:generate
cargo run -- project:init engram --repo=..
cargo run -- project:serve engram   # or: laravel dev (legacy single-instance .env flow)
cargo test                          # Rust suite
npm run types:check && npm run build
```

Point `app/.env` (`APP_URL`, `SERVER_PORT`, `SERVER_HOST`, `VAULT_PATH`,
`DATABASE_URL`) at the instance to develop against it directly. Layout:
`app/` server + UI, `desktop/` tray supervisor and installer, `scripts/`
MCP setup helpers, `docs/` guides. Two-minute demo: [docs/DEMO.md](docs/DEMO.md).

## Status

- **v0.1.0 in preparation.** Windows installer is currently **unsigned**
  (SmartScreen may warn) while free Authenticode signing via the SignPath
  Foundation is being set up - see [docs/SIGNING.md](docs/SIGNING.md).
- macOS/Linux bundles exist in CI but their first runs are untested.
- The tray updater endpoint is a placeholder until releases are hosted.

## License

MIT - see [LICENSE](LICENSE).