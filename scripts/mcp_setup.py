#!/usr/bin/env python3
"""Configure MCP clients (harnesses) to talk to a running Engram server.

Engram serves MCP over HTTP at http://localhost:8000/api/mcp. This
script merges an "engram" entry into each harness's own config file
(project-local configs for Claude Code / Cursor / VS Code / OpenCode,
per-user configs for Claude Desktop / Windsurf / Devin), preserving
any other servers already configured. Zed's settings file is JSONC,
so for Zed it only prints the snippet to paste.

Usage:
  python scripts/mcp_setup.py [--harness NAME[,NAME...]] [--url URL] [--dry-run]

Harnesses: opencode, claude-code, cursor, vscode, claude-desktop,
           windsurf, devin, zed, kilo, kilo-vscode, hermes, codex,
           commandcode, all (default)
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
    args = parser.parse_args()

    known = ["opencode", "claude-code", "cursor", "vscode", "claude-desktop", "windsurf", "devin", "zed", "kilo", "kilo-vscode", "hermes", "codex", "commandcode"]
    requested = [name.strip() for name in args.harness.split(",") if name.strip()]
    if requested == ["all"]:
        requested = known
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
            path, top_key, entry = users[name]
            merge_entry(path, top_key, entry, args.dry_run)
        elif name == "hermes":
            hermes_home = os.environ.get("HERMES_HOME")
            hermes_path = (Path(hermes_home) / "config.yaml") if hermes_home else (Path.home() / ".hermes" / "config.yaml")
            ensure_hermes(hermes_path, args.url, args.dry_run)
        elif name == "codex":
            codex_home = os.environ.get("CODEX_HOME")
            codex_path = (Path(codex_home) / "config.toml") if codex_home else (Path.home() / ".codex" / "config.toml")
            ensure_codex(codex_path, args.url, args.dry_run)
        elif name == "zed":
            zed_snippet(args.url)

    print("\nNext: restart the harness (or reload its MCP servers), then ask it to list tools / call context.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
