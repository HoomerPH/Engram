# Engram

A local-first memory substrate shared by agents and humans: a knowledge graph
that agents read and write over MCP, a taste profile learned from corrections,
and a notepad UI where you can see and edit everything.

## Layout

    Engram/
    |-- app/       Laravel Rust application (UI, MCP endpoint, jobs)
    |-- vault/     Markdown vault (source of truth for notes)
    |-- docs/      Plans and specs

## Stack

- Laravel Rust 0.3 (Axum + Tokio), Inertia + React + TypeScript
- SQLite at app/storage/app/engram.sqlite
- MCP over HTTP at POST /api/mcp
- Desktop shell (Tauri) in desktop/ — see desktop/README.md
- Agent harnesses (OpenCode, Claude Code, Cursor, VS Code, Claude Desktop, Windsurf/Devin, Zed, Kilo, Hermes, CommandCode, Codex): scripts/setup-mcp.ps1 or docs/MCP-SETUP.md
- Open source (MIT, see LICENSE). Windows releases are Authenticode-signed for free via the SignPath Foundation — see docs/SIGNING.md

## Local first

Engram runs entirely on this machine: the server binds 127.0.0.1 only, data lives in
SQLite and the markdown vault, and the fonts are bundled (no CDN at runtime).
Embeddings are optional and, when used, should point at a localhost model runtime.
Without one, search uses keywords plus the graph.

## Dev

    cd app
    cp .env.example .env
    cargo run -- key:generate
    cargo run -- project:init engram --repo=..
    laravel dev            # legacy single-instance dev server (app/.env)

Engram runs one instance per project: `project:init <slug>` allocates a
permanent port, creates `~/.engram/projects/<slug>/` (vault + SQLite DB),
migrates it, and writes that repo's harness MCP configs. The desktop tray
app supervises every registered project (spawn at login, restart on crash);
headless, use `cargo run -- project:serve <slug>`. Point app/.env at the
instance (APP_URL/SERVER_PORT/VAULT_PATH/DATABASE_URL) to develop against
it, or keep the legacy single-instance `.env` flow above. Memories, notes
and taste never cross projects - there is no global instance.

## Demo

[![Engram launch film — living screencast](engram-living-screencast/poster.jpg)](engram-living-screencast/engram-living-screencast.mp4)

Watch the launch film (70 s, living-screencast): write, agent memory over MCP,
learned taste, your approval — then run it yourself below.

    cd app
    cargo run -- migrate
    cargo run -- demo:seed
    laravel dev

See [docs/DEMO.md](docs/DEMO.md) for the 2-minute flow.

## Embeddings

Semantic recall is optional and rides whatever embedding endpoint the harness exposes.
Set these in app/.env:

    EMBEDDING_API_URL=https://your-harness/v1/embeddings
    EMBEDDING_MODEL=your-embedding-model
    EMBEDDING_API_KEY=...        # optional, sent as a bearer token

The endpoint must speak the OpenAI embeddings shape: {"model", "input"} in,
{"data": [{"embedding": [...]}]} out. Chat models cannot embed; the harness must
expose an embedding model. Point the URL at that endpoint, and per-subagent
models simply change EMBEDDING_MODEL.

Without these variables Engram falls back to keyword + graph search.
Backfill existing memories with: cargo run -- embed:backfill
