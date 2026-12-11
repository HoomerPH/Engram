# MCP Setup for Agent Harnesses

Engram speaks MCP (Model Context Protocol) over HTTP at
`http://localhost:8000/api/mcp`. Any MCP client that can reach that URL
gets the same tools: `context`, `memory_search`, `memory_read`,
`memory_write`, `memory_forget`, `episode_save`, `taste_record`,
`taste_list`, `taste_propose`, `note_create`, `note_search`,
`vault_index`, `memory_export`, `app_info` (app paths/layout).

Prerequisites:

- The Engram server is running: `laravel dev` in `app/`, `cargo run`
  in `app/`, or the desktop app (closing its window hides it to the
  tray and the server stays up for agents).
- Python 3 (only for the setup script and the stdio bridge).

## Quick setup (recommended)

From the repo root:

```powershell
# Windows: configure every harness (use -DryRun to preview first)
scripts/setup-mcp.ps1
scripts/setup-mcp.ps1 -DryRun
```

```bash
# macOS / Linux
scripts/setup-mcp.sh all
scripts/setup-mcp.sh all --dry-run
```

Equivalent direct invocation (all platforms):

```bash
python scripts/mcp_setup.py --harness all
python scripts/mcp_setup.py --harness claude-code,cursor --dry-run
```

The script health-checks the server, then merges an `engram` entry
into each harness's config (preserving other servers already there).
Project-local configs are committed in this repo; per-user configs
(Claude Desktop, Windsurf/Devin) are written to their standard
locations. Zed's settings file is JSONC, so the script prints the
snippet instead of editing it.

Then restart the harness (or reload its MCP servers).

## Per-harness notes

### OpenCode (already wired)

`opencode.json` at the repo root registers Engram as a remote server.
Restart OpenCode after the server is up; the `engram` tools appear in
sessions opened in this repo (and you can copy the same block into a
user config for all projects).

### Claude Code

Project config committed at `.mcp.json`:

```json
{
  "mcpServers": {
    "engram": { "type": "http", "url": "http://localhost:8000/api/mcp" }
  }
}
```

Claude Code asks for approval before using project-scoped servers.
For a user-level entry instead:

```bash
claude mcp add --transport http -s user engram http://localhost:8000/api/mcp
```

Note: an entry with `url` but no `"type": "http"` is treated as a
stdio server and skipped with an error.

### Cursor

Project config committed at `.cursor/mcp.json` (`url` +
`"transportType": "http"`). Refresh MCP servers in Cursor settings
after editing. Global config: `~/.cursor/mcp.json`.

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
Restart Claude Desktop after setup. (The "custom connector" UI is
oriented at public HTTPS servers and is not a fit for localhost.)

### Windsurf / Devin Desktop

Both read `mcp_config.json` with an entry like
`{"mcpServers": {"engram": {"url": "http://localhost:8000/api/mcp"}}}`.
The setup script writes both locations (legacy Windsurf
`~/.codeium/windsurf/` and Devin `%APPDATA%\devin\` /
`~/.config/devin/`), then press refresh in the MCP panel.

### Zed

Zed supports remote servers directly. Merge into your settings file
(`zed: open settings file`):

```json
{
  "context_servers": {
    "engram": { "url": "http://localhost:8000/api/mcp" }
  }
}
```

### Any other MCP client

- HTTP-capable: point it at `http://localhost:8000/api/mcp`.
- Stdio-only: launch the bridge instead:
  `python mcp-bridge/engram_mcp_bridge.py`
  (override the endpoint with the `ENGRAM_MCP_URL` environment variable).

### Kilo

Kilo CLI is an OpenCode fork and uses the same shape: project config
committed at `kilo.json` (`mcp` -> `engram` -> `type: "remote"`), or
global `~/.config/kilo/kilo.json`. The legacy Kilo VS Code extension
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
    url: "http://localhost:8000/api/mcp"
```

Restart Hermes; its tools appear prefixed `mcp_engram_*`. (Hermes
also accepts stdio `command` entries — the bridge works there too.)

### Command Code

Command Code's project scope is the same root `.mcp.json` Claude Code
uses, so the committed file already covers project scope. Equivalents:

```bash
cmd mcp add --transport http --scope project engram http://localhost:8000/api/mcp
cmd mcp add --transport http --scope user engram http://localhost:8000/api/mcp
```

### Muse

Codex (CLI, IDE extension, and desktop app share one config) reads
`~/.codex/config.toml`. The setup script merges:

```toml
[mcp_servers.engram]
url = "http://localhost:8000/api/mcp"
```

Or use the CLI: `codex mcp add engram --url http://localhost:8000/api/mcp`.
Verify with `/mcp` inside Codex. Project-scoped `.codex/config.toml`
only loads for trusted projects.
## Changing the server port

Port 8000 is heavily contended on dev machines. To move Engram:

1. Open the **MCP Setup** page in the app and use the Host/Port form
   (it checks the port is free, then writes `SERVER_HOST`,
   `SERVER_PORT`, and `APP_URL` to `.env`).
   Equivalent by hand: edit those three keys in the server home
   `.env` (see "App files" below).
2. Restart Engram (quit the tray app and reopen it, or restart
   `laravel dev`).
3. Regenerate agent configs against the new endpoint:
   `python scripts/mcp_setup.py --harness all --url http://127.0.0.1:<new-port>/api/mcp`,
   then restart your agents.

The bind host stays `127.0.0.1`: binding the name `localhost` can
resolve to IPv6-only on some systems, leaving IPv4 clients refused.
The desktop shell reads the configured endpoint from `.env` at
launch, so tray/MCP behavior follows the same setting.

## App files: inspect and customize

Everything is plain files on this machine — no black box. The
**MCP Setup page** lists the live paths, and the `app_info` MCP tool
returns them programmatically (paths only, never secrets), so a
filesystem-capable agent such as Hermes can locate everything itself.

| What | Dev (this repo) | Installed (Windows, per-user) |
| --- | --- | --- |
| Server home | `app/` in the repo | `%LOCALAPPDATA%\Engram\` |
| Config | `app/.env` | `<home>\.env` (generated on first run; contains `APP_KEY` — treat as secret, don't paste it into chats) |
| Database | `<home>\storage\app\engram.sqlite` | same relative path under the install dir |
| Logs | `<home>\storage\logs\` | same |
| Vault (notes) | repo `vault/` (via `VAULT_PATH`) | `Documents\EngramVault` by default |
| Bundled assets | `app/public`, `app/database`, `app/resources` | copies inside the install dir |

Customization notes:

- `.env`, `storage/`, and the vault **persist across upgrades**;
  bundled `public/`, `database/`, and `resources/` are overwritten
  by newer installers — don't edit those in the install dir.
- Safe to edit with the server stopped: vault markdown (reindexed on
  next save/boot), `.env` config keys (port above, `VAULT_PATH`,
  embedding settings), and the SQLite DB with any SQLite client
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