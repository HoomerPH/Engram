#!/usr/bin/env python3
"""Configure MCP clients (harnesses) to talk to a running Engram server.

Engram runs one instance per project (own port, vault, database).
Agents reach their project's instance through PER-REPO harness
configs - engram project:init <slug> (server CLI or tray app)
creates the instance and writes those configs. This script is the
manual fallback for the same per-repo files, plus --clean-globals
to strip Engram from every GLOBAL harness config (the old model,
which broke isolation: one global entry served every repo).

Usage:
  python scripts/mcp_setup.py [--harness NAME[,NAME...]] [--url URL] [--dry-run]
  python scripts/mcp_setup.py --clean-globals [--dry-run]

Harnesses: opencode, claude-code, cursor, vscode, kilo, commandcode
(project scope; this is what "all" now means), plus global-scope
claude-desktop, windsurf, devin, zed, kilo-vscode, hermes, codex
(only when named explicitly - they share one instance across repos).
"""

import argparse
import json
import os
import platform
import sys
import urllib.request
from pathlib import Path

DEFAULT_URL = "http://localhost:8000/api/mcp"
SERVER_NAME = "engram"


def repo_root():
    return Path(__file__).resolve().parent.parent


def bridge_path():
    return repo_root() / "mcp-bridge" / "engram_mcp_bridge.py"


def load_json(path):
    if not path.exists():
        return {}
    try:
        data = json.loads(path.read_text(encoding="utf-8"))
    except json.JSONDecodeError as error:
        raise SystemExit(f"error: {path} is not valid JSON ({error}); fix or remove it first")
    if not isinstance(data, dict):
        raise SystemExit(f"error: {path} does not contain a JSON object; refusing to overwrite")
    return data


def merge_entry(path, top_key, entry, dry_run):
    data = load_json(path)
    bucket = data.setdefault(top_key, {})
    if not isinstance(bucket, dict):
        bucket = {}
        data[top_key] = bucket
    bucket[SERVER_NAME] = entry
    rendered = json.dumps({top_key: {SERVER_NAME: entry}}, indent=2)
    if dry_run:
        print(f"[dry-run] would merge into {path}:\n{rendered}")
        return
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")
    print(f"wrote {path}")


def app_support_dir(app_name):
    system = platform.system()
    if system == "Windows":
        base = os.environ.get("APPDATA")
        return Path(base) / app_name if base else Path.home() / "AppData" / "Roaming" / app_name
    if system == "Darwin":
        return Path.home() / "Library" / "Application Support" / app_name
    xdg = os.environ.get("XDG_CONFIG_HOME")
    return (Path(xdg) if xdg else Path.home() / ".config") / app_name


def project_configs(url):
    root = repo_root()
    return {
        "claude-code": (root / ".mcp.json", "mcpServers", {"type": "http", "url": url}),
        "cursor": (root / ".cursor" / "mcp.json", "mcpServers", {"url": url, "transportType": "http"}),
        "vscode": (root / ".vscode" / "mcp.json", "servers", {"type": "http", "url": url}),
        "opencode": (root / "opencode.json", "mcp", {"type": "remote", "url": url, "enabled": True}),
        # Kilo CLI is an OpenCode fork: same mcp/remote shape in kilo.json.
        "kilo": (root / "kilo.json", "mcp", {"type": "remote", "url": url, "enabled": True}),
        # CommandCode project scope is the same .mcp.json Claude Code uses.
        "commandcode": (root / ".mcp.json", "mcpServers", {"type": "http", "url": url}),
    }


def vscode_global_storage():
    system = platform.system()
    if system == "Windows":
        base = os.environ.get("APPDATA")
        return Path(base) / "Code" / "User" / "globalStorage" if base else Path.home() / "AppData" / "Roaming" / "Code" / "User" / "globalStorage"
    if system == "Darwin":
        return Path.home() / "Library" / "Application Support" / "Code" / "User" / "globalStorage"
    return Path.home() / ".config" / "Code" / "User" / "globalStorage"


def user_configs(url):
    bridge_entry = {
        "command": sys.executable,
        "args": [str(bridge_path())],
        "env": {"ENGRAM_MCP_URL": url},
    }
    http_entry = {"url": url}
    return {
        # Claude Desktop's config file only supports stdio servers, so it
        # launches the bridge, which forwards to Engram over HTTP.
        "claude-desktop": (app_support_dir("Claude") / "claude_desktop_config.json", "mcpServers", bridge_entry),
        # Legacy Windsurf location (still read by older builds).
        "windsurf": (Path.home() / ".codeium" / "windsurf" / "mcp_config.json", "mcpServers", http_entry),
        # Windsurf is now Devin Desktop; its agent reads this path.
        "devin": (app_support_dir("devin") / "mcp_config.json", "mcpServers", http_entry),
        # Kilo Code's legacy VS Code extension host: stdio only, so bridge.
        "kilo-vscode": (vscode_global_storage() / "kilocode.kilocode" / "mcp_settings.json", "mcpServers", bridge_entry),
    }



def global_json_targets():
    targets = [(path, top_key) for path, top_key, _entry in user_configs(DEFAULT_URL).values()]
    xdg = os.environ.get("XDG_CONFIG_HOME")
    config_home = Path(xdg) if xdg else Path.home() / ".config"
    targets += [
        (config_home / "opencode" / "opencode.json", "mcp"),
        (config_home / "kilo" / "kilo.json", "mcp"),
        (Path.home() / ".claude.json", "mcpServers"),
        (Path.home() / ".cursor" / "mcp.json", "mcpServers"),
        (Path.home() / ".commandcode" / "mcp.json", "mcpServers"),
    ]
    return targets


def remove_entry(path, top_key, dry_run):
    if not path.exists():
        print(f"clean: {path} (absent, skipped)")
        return
    try:
        data = json.loads(path.read_text(encoding="utf-8"))
    except json.JSONDecodeError:
        print(f"clean: {path} (not plain JSON; remove the engram entry by hand)")
        return
    bucket = data.get(top_key) if isinstance(data, dict) else None
    if not isinstance(bucket, dict) or SERVER_NAME not in bucket:
        print(f"clean: {path} (no engram entry)")
        return
    if dry_run:
        print(f"[dry-run] would remove engram from {path}")
        return
    del bucket[SERVER_NAME]
    path.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")
    print(f"cleaned {path}")


def remove_hermes_entry(path, dry_run):
    if not path.exists():
        print(f"clean: {path} (absent, skipped)")
        return
    lines = path.read_text(encoding="utf-8").splitlines()
    start = next((i for i, line in enumerate(lines) if line.startswith("mcp_servers:")), None)
    if start is None:
        print(f"clean: {path} (no mcp_servers section)")
        return
    kept = []
    skipping = False
    removed = False
    for line in lines[start + 1:]:
        indent = len(line) - len(line.lstrip())
        if line.strip() == "engram:" and indent == 2:
            skipping = True
            removed = True
            continue
        if skipping and line.strip() and indent <= 2:
            skipping = False
        if not skipping:
            kept.append(line)
    if not removed:
        print(f"clean: {path} (no engram entry)")
        return
    if dry_run:
        print(f"[dry-run] would remove engram from {path}")
        return
    new_lines = lines[: start + 1] + kept
    path.write_text("\n".join(new_lines) + "\n", encoding="utf-8")
    print(f"cleaned {path}")


def remove_codex_entry(path, dry_run):
    if not path.exists():
        print(f"clean: {path} (absent, skipped)")
        return
    header = "[mcp_servers.engram]"
    lines = path.read_text(encoding="utf-8").splitlines()
    start = next((i for i, line in enumerate(lines) if line.strip() == header), None)
    if start is None:
        print(f"clean: {path} (no engram section)")
        return
    end = next((i for i in range(start + 1, len(lines)) if lines[i].strip().startswith("[")), len(lines))
    if dry_run:
        print(f"[dry-run] would remove engram from {path}")
        return
    new_lines = lines[:start] + lines[end:]
    path.write_text("\n".join(new_lines) + "\n", encoding="utf-8")
    print(f"cleaned {path}")


def clean_globals(dry_run):
    print("Removing Engram from global harness configs (per-project instances use per-repo configs instead)...")
    for path, top_key in global_json_targets():
        remove_entry(path, top_key, dry_run)
    hermes_home = os.environ.get("HERMES_HOME")
    hermes_path = (Path(hermes_home) / "config.yaml") if hermes_home else (Path.home() / ".hermes" / "config.yaml")
    remove_hermes_entry(hermes_path, dry_run)
    codex_home = os.environ.get("CODEX_HOME")
    codex_path = (Path(codex_home) / "config.toml") if codex_home else (Path.home() / ".codex" / "config.toml")
    remove_codex_entry(codex_path, dry_run)
    zed_settings = app_support_dir("Zed") / "settings.json"
    if zed_settings.exists():
        print(f"clean: {zed_settings} is JSONC - remove the engram entry under context_servers by hand")
    print("Done. Restart affected harnesses; register each repo with: engram project:init <slug>")
    return 0



def zed_snippet(url):
    settings = app_support_dir("Zed") / "settings.json"
    snippet = json.dumps({"context_servers": {SERVER_NAME: {"url": url}}}, indent=2)
    print(f"Zed settings are JSONC and edited by hand ({settings}). Merge in:\n{snippet}")


def ensure_hermes(path, url, dry_run):
    entry = ["  engram:", f"    url: {json.dumps(url)}"]
    lines = path.read_text(encoding="utf-8").splitlines() if path.exists() else []
    start = next((i for i, line in enumerate(lines) if line.startswith("mcp_servers:")), None)
    if start is None:
        new_lines = lines + ([""] if lines else []) + ["mcp_servers:"] + entry
    else:
        # Remove any existing engram block inside mcp_servers:.
        block_start = start + 1
        block_end = block_start
        while block_end < len(lines) and (not lines[block_end].strip() or lines[block_end][0] in " \t"):
            block_end += 1
        kept = lines[block_start:block_end]
        # Drop the old entry header and its child lines (indent deeper than 2 spaces).
        cleaned = []
        skipping = False
        for line in kept:
            indent = len(line) - len(line.lstrip())
            if line.strip() == "engram:":
                skipping = True
                continue
            if skipping and line.strip() and indent <= 2:
                skipping = False
            if not skipping:
                cleaned.append(line)
        new_lines = lines[: block_start] + entry + cleaned + lines[block_end:]
    if dry_run:
        print(f"[dry-run] would merge into {path}:\n" + "\n".join(entry))
        return
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text("\n".join(new_lines) + "\n", encoding="utf-8")
    print(f"wrote {path}")


def ensure_codex(path, url, dry_run):
    header = "[mcp_servers.engram]"
    body = [header, f"url = {json.dumps(url)}"]
    lines = path.read_text(encoding="utf-8").splitlines() if path.exists() else []
    start = next((i for i, line in enumerate(lines) if line.strip() == header), None)
    if start is None:
        new_lines = lines + ([""] if lines else []) + body
    else:
        end = next((i for i in range(start + 1, len(lines)) if lines[i].strip().startswith("[")), len(lines))
        new_lines = lines[:start] + body + lines[end:]
    if dry_run:
        print(f"[dry-run] would merge into {path}:\n" + "\n".join(body))
        return
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text("\n".join(new_lines) + "\n", encoding="utf-8")
    print(f"wrote {path}")


def check_server(url):
    base = url[: -len("/api/mcp")] if url.endswith("/api/mcp") else url
    probe = base + "/api/version"
    try:
        with urllib.request.urlopen(probe, timeout=2) as response:
            json.loads(response.read().decode("utf-8"))
        print(f"ok: Engram server reachable at {base}")
        return True
    except Exception as error:
        print(
            f"warning: Engram not reachable at {probe} ({error}).\n"
            "Start it first (laravel dev in app/, or the desktop app), "
            "then restart your harness so it picks up the tools."
        )
        return False


def main():
    parser = argparse.ArgumentParser(description="Merge Engram MCP config into agent harnesses.")
    parser.add_argument("--harness", default="all", help="comma-separated: opencode, claude-code, cursor, vscode, claude-desktop, windsurf, devin, zed, all")
    parser.add_argument("--url", default=DEFAULT_URL, help="Engram MCP endpoint URL")
    parser.add_argument("--dry-run", action="store_true", help="print planned writes without changing files")
    parser.add_argument("--clean-globals", action="store_true", help="remove engram from every global harness config, then exit")
    args = parser.parse_args()
    if args.clean_globals:
        return clean_globals(args.dry_run)

    known = ["opencode", "claude-code", "cursor", "vscode", "claude-desktop", "windsurf", "devin", "zed", "kilo", "kilo-vscode", "hermes", "codex", "commandcode"]
    requested = [name.strip() for name in args.harness.split(",") if name.strip()]
    if requested == ["all"]:
        # "all" is project scope only: global installs broke isolation
        # (one entry served every repo). Name a global harness
        # explicitly to install it anyway.
        requested = ["opencode", "claude-code", "cursor", "vscode", "kilo", "commandcode"]
        print("note: --harness all now means per-repo (project) configs only; use --clean-globals to strip old global entries")
    unknown = [name for name in requested if name not in known]
    if unknown:
        parser.error(f"unknown harness(es): {', '.join(unknown)} (known: {', '.join(known)}, all)")

    check_server(args.url)

    projects = project_configs(args.url)
    users = user_configs(args.url)
    for name in requested:
        if name in projects:
            path, top_key, entry = projects[name]
            merge_entry(path, top_key, entry, args.dry_run)
        elif name in users:
            print(f"warning: installing engram into GLOBAL config for {name} - it will serve every repo, breaking per-project isolation")
            path, top_key, entry = users[name]
            merge_entry(path, top_key, entry, args.dry_run)
        elif name == "hermes":
            hermes_home = os.environ.get("HERMES_HOME")
            hermes_path = (Path(hermes_home) / "config.yaml") if hermes_home else (Path.home() / ".hermes" / "config.yaml")
            print("warning: installing engram into GLOBAL Hermes config - it will serve every repo, breaking per-project isolation")
            ensure_hermes(hermes_path, args.url, args.dry_run)
        elif name == "codex":
            codex_home = os.environ.get("CODEX_HOME")
            codex_path = (Path(codex_home) / "config.toml") if codex_home else (Path.home() / ".codex" / "config.toml")
            print("warning: installing engram into GLOBAL Codex config - it will serve every repo, breaking per-project isolation")
            ensure_codex(codex_path, args.url, args.dry_run)
        elif name == "zed":
            print("warning: Zed settings are global - the snippet below serves every repo from one instance")
            zed_snippet(args.url)

    print("\nNext: restart the harness (or reload its MCP servers), then ask it to list tools / call context.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
