# MCP Setup for Agent Harnesses

Engram runs **one instance per project**: each project gets its own
port, vault and database, so memories, notes, taste and episodes
never cross projects. An instance speaks MCP (Model Context
Protocol) over HTTP at `http://127.0.0.1:<instance-port>/api/mcp`
(the port is assigned once by `project:init` and stored in the
registry). Any MCP client that can reach that URL gets the same
tools: `context`, `memory_search`, `memory_read`,
`memory_write`, `memory_forget`, `episode_save`, `taste_record`,
`taste_list`, `taste_propose`, `note_create`, `note_search`,
`vault_index`, `memory_export`, `app_info` (app paths/layout),
`taste_approve`, `taste_reject`, `taste_delete`, `inbox_review`
(agent notes), `note_delete` (to Trash), `observation_delete`.


Prerequisites:

- The project's Engram instance is running: the desktop (tray)
  supervisor starts every registered project at login, or run one
  headless with `engram project:serve <slug>`. (Legacy single-instance
  dev via `laravel dev` in `app/` still works against `app/.env`.)

- Python 3 (only for the setup script and the stdio bridge).

## Quick setup: register the project (recommended)

One command per repo - from the server CLI (`cargo run -- project:init <slug>`
in dev, `engram project:init <slug>` from an install) or the tray
app's **Register Project...**:

    engram project:init my-project
    # run inside the repo, or: engram project:init my-project --repo=/path/to/repo

It:

- allocates a permanent port (first free from 18200, bind-checked)
  in `~/.engram/registry.json`,
- creates the central store `~/.engram/projects/<slug>/` (vault +
  `engram.sqlite`) and migrates the database,
- points the repo's harness configs at the instance: creates
  `.mcp.json`, and merges an `engram` entry into harness config
  files that already exist in the repo (`.cursor/mcp.json`,
  `.vscode/mcp.json`, `opencode.json`, `kilo.json`), leaving
  unparseable (JSONC) files untouched with a note.

The tray supervisor starts every registered project at login,
restarts crashed servers with backoff, and picks up registry
changes live. Headless equivalents:

    engram project:list
    engram project:serve my-project   # foreground server for one project
    engram project:rm my-project      # unregister (store kept on disk, never deleted)

Then restart the harness (or reload its MCP servers) in that repo.

Manual fallback (same per-repo files, no instance creation):

    python scripts/mcp_setup.py --harness all --url http://127.0.0.1:<instance-port>/api/mcp

`--harness all` now means project-scope harnesses only. Global-scope
harnesses install only when named explicitly (with a warning).

## Removing old global installs

The previous model installed one shared instance into global harness
configs, so every repo's agents talked to the same memories. Strip
those entries (per-repo configs are untouched):

    python scripts/mcp_setup.py --clean-globals [--dry-run]

Covers Claude Desktop, Windsurf/Devin, Kilo VS Code legacy, Hermes,
Codex, Zed (manual: JSONC), and user-level OpenCode/Kilo/Claude
Code/Cursor/CommandCode configs. Then register each repo as above.


## Per-harness notes

### OpenCode (already wired)

`opencode.json` at the repo root registers Engram as a remote server.
Restart OpenCode after the server is up; the `engram` tools appear in
sessions opened in this repo (Per-repo only: a user-level/global opencode config would point every repo at this one instance.).

### Claude Code

Project config committed at `.mcp.json`:

```json
{
  "mcpServers": {
    "engram": { "type": "http", "url": "http://127.0.0.1:<instance-port>/api/mcp" }
  }
}
```

Claude Code asks for approval before using project-scoped servers.
Keep it project-scoped: a user-level entry (`claude mcp add -s user ...`) serves every repo from one instance and breaks isolation.

Note: an entry with `url` but no `"type": "http"` is treated as a
stdio server and skipped with an error.

### Cursor

Project config committed at `.cursor/mcp.json` (`url` +
`"transportType": "http"`). Refresh MCP servers in Cursor settings
after editing. Keep it project-scoped; a global `~/.cursor/mcp.json` entry would serve every repo from this instance.

### VS Code (Copilot)

Workspace config committed at `.vscode/mcp.json` (top-level
`servers`, `"type": "http"`). Start it from the MCP section of the
chat view. Newer VS Code also reads the portable root `.mcp.json`
(`mcpServers` format, same file Claude Code uses).

### Claude Desktop (via the stdio bridge)

Claude Desktop's config file only supports stdio servers
(`command`/`args`) — a `url`-only entry is ignored. The setup script
therefore registers the stdio bridge (`mcp-bridge/engram_mcp_bridge.py`,
Python standard library only) in:

- Windows: `%APPDATA%\Claude\claude_desktop_config.json`
- macOS: `~/Library/Application Support/Claude/claude_desktop_config.json`
- Linux: `~/.config/Claude/claude_desktop_config.json`

The bridge forwards each JSON-RPC message to Engram over HTTP.
Restart Claude Desktop after setup. Note this config is global-only: the bridge always forwards to the instance in the snippet, whichever project you are in. (The "custom connector" UI is
oriented at public HTTPS servers and is not a fit for localhost.)

### Windsurf / Devin Desktop

Both read `mcp_config.json` with an entry like
`{"mcpServers": {"engram": {"url": "http://127.0.0.1:<instance-port>/api/mcp"}}}`.
The setup script writes both locations (legacy Windsurf
`~/.codeium/windsurf/` and Devin `%APPDATA%\devin\` /
`~/.config/devin/`), then press refresh in the MCP panel. Caution: this config is global-only, so it reaches this one instance from every repo.

### Zed

Zed supports remote servers directly (global settings - the entry reaches this instance from every project). Merge into your settings file
(`zed: open settings file`):

```json
{
  "context_servers": {
    "engram": { "url": "http://127.0.0.1:<instance-port>/api/mcp" }
  }
}
```

### Any other MCP client

- HTTP-capable: point it at `http://127.0.0.1:<instance-port>/api/mcp`.
- Stdio-only: launch the bridge instead:
  `python mcp-bridge/engram_mcp_bridge.py`
  (override the endpoint with the `ENGRAM_MCP_URL` environment variable).

### Kilo

Kilo CLI is an OpenCode fork and uses the same shape: project config
committed at `kilo.json` (`mcp` -> `engram` -> `type: "remote"`). Keep it project-scoped; the global kilo config would serve every repo from one instance. The legacy Kilo VS Code extension
instead reads stdio servers from `mcp_settings.json` in VS Code's
global storage (`Code/User/globalStorage/kilocode.kilocode/`; the
folder name varies by VS Code flavor), so the setup script's
`kilo-vscode` harness registers the bridge there.

### Hermes Agent

Hermes reads `~/.hermes/config.yaml` (or `$HERMES_HOME/config.yaml`).
The setup script merges:

```yaml
mcp_servers:
  engram:
    url: "http://127.0.0.1:<instance-port>/api/mcp"
```

Restart Hermes; its tools appear prefixed `mcp_engram_*`. Caution: Hermes config is global-only, so Hermes always talks to the instance in this snippet, whichever repo launched it. (Hermes
also accepts stdio `command` entries — the bridge works there too.)

### Command Code

Command Code's project scope is the same root `.mcp.json` Claude Code
uses, so the committed file already covers project scope. Equivalents:

```bash
cmd mcp add --transport http --scope project engram http://127.0.0.1:<instance-port>/api/mcp
```

A `--scope user` install is global and breaks per-project isolation.

### Muse

Codex (CLI, IDE extension, and desktop app share one config) reads
`~/.codex/config.toml`. The setup script merges:

```toml
[mcp_servers.engram]
url = "http://127.0.0.1:<instance-port>/api/mcp"
```

Or use the CLI: `codex mcp add engram --url http://127.0.0.1:<instance-port>/api/mcp`.
Verify with `/mcp` inside Codex. Project-scoped `.codex/config.toml`
only loads for trusted projects. The shared `~/.codex/config.toml` is global scope: every repo using Codex would reach this one instance.
## Ports and the registry

Ports are assigned once by `project:init` (first free port from
18200, bind-checked) and stored in `~/.engram/registry.json`
(`ENGRAM_HOME` overrides the home directory). The supervisor always
binds the registered port, so per-repo MCP URLs never rot.

To move a project to another port: edit `port` in registry.json
(unique and free), restart the supervisor (or re-run
`project:serve`), and update the repo harness configs - or
`project:rm <slug>` then `project:init <slug>` again (vault and DB
are kept; a fresh port is allocated and configs rewritten).

The bind host stays `127.0.0.1`: binding the name `localhost` can
resolve to IPv6-only on some systems, leaving IPv4 clients refused.

Legacy single-instance dev (no registry): `laravel dev` in `app/`
still works against `app/.env` (`SERVER_HOST` / `SERVER_PORT` /
`APP_URL` as in `.env.example`); point those keys (plus
`VAULT_PATH` / `DATABASE_URL`) at a registered instance to develop
against it directly.


## App files: inspect and customize

Everything is plain files on this machine — no black box. The
**MCP Setup page** lists the live paths, and the `app_info` MCP tool
returns them programmatically (paths only, never secrets), so a
filesystem-capable agent such as Hermes can locate everything itself.

| What | Dev (this repo) | Installed (Windows, per-user) |
| --- | --- | --- |
| Server home | `app/` in the repo | `%LOCALAPPDATA%\Engram\` |
| Config | `app/.env` | `<home>\.env` (generated on first run; contains `APP_KEY` — treat as secret, don't paste it into chats) |
| Database (per project) | `~/.engram/projects/<slug>/engram.sqlite` (legacy dev: `app/storage/app/engram.sqlite`) | same central store under the user profile |
| Logs | `<home>\storage\logs\` | same |
| Vault (notes, per project) | `~/.engram/projects/<slug>/vault/` (legacy dev: repo `vault/` via `VAULT_PATH`) | same central store |
| Registry | `~/.engram/registry.json` (slug -> port/repo per project) | same |
| Bundled assets | `app/public`, `app/database`, `app/resources` | copies inside the install dir |

Customization notes:

- `.env`, `storage/`, the vault and `~/.engram/` (registry + per-project stores) **persist across upgrades**;
  bundled `public/`, `database/`, and `resources/` are overwritten
  by newer installers — don't edit those in the install dir.
- Safe to edit with the server stopped: vault markdown (reindexed on
  next save/boot), `.env` config keys (`VAULT_PATH`, embedding settings; ports live in the registry),
  and the SQLite DB with any SQLite client
  (copy the `-wal` file along, or checkpoint first).
- Logs under `storage/logs/` (dev) / the redirect files the shell
  writes are the first place to look when an agent connection fails.
## Verify

With the server running, ask the agent to list its tools or call
`context` with any task. From a shell:

```bash
python mcp-bridge/test_bridge.py
```

## Troubleshooting

| Symptom | Fix |
| --- | --- |
| Tools missing in harness | Start the server first, then restart/reload the harness. |
| Claude Code: server skipped, "`url` but no `type`" | Add `"type": "http"` (the committed `.mcp.json` already has it). |
| Claude Desktop ignores the entry | It needs `command`/`args` (the bridge), not a bare `url`. Re-run setup. |
| Connection refused | Nothing on :8000 — start Engram; check no other app took the port. |
| Bridge cannot reach Engram | Its `ENGRAM_MCP_URL` must match the running server; the error is returned to the client as a JSON-RPC error. |

## Security

There is no authentication: binding to `127.0.0.1` is the boundary.
Any local process can call these tools (read/write memories and
notes). Never port-forward or rebind the server to a public
interface.