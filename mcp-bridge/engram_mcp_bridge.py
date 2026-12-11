#!/usr/bin/env python3
"""Stdio <-> HTTP MCP bridge for Engram.

Engram speaks MCP over HTTP (POST /api/mcp). Harnesses that only
support stdio servers (e.g. Claude Desktop's config file) launch this
script, write newline-delimited JSON-RPC messages to its stdin, and
read responses from stdout. Each request is forwarded to Engram's
HTTP endpoint; notifications are forwarded without emitting a reply.

Environment:
  ENGRAM_MCP_URL   Engram MCP endpoint (default http://localhost:8000/api/mcp)
"""

import json
import os
import sys
import urllib.error
import urllib.request

MCP_URL = os.environ.get("ENGRAM_MCP_URL", "http://localhost:8000/api/mcp")
TIMEOUT_SECONDS = 120


def post_message(message):
    body = json.dumps(message).encode("utf-8")
    request = urllib.request.Request(
        MCP_URL,
        data=body,
        headers={"Content-Type": "application/json"},
        method="POST",
    )
    with urllib.request.urlopen(request, timeout=TIMEOUT_SECONDS) as response:
        raw = response.read().decode("utf-8")
    if not raw.strip():
        return None
    parsed = json.loads(raw)
    # Engram answers notifications with JSON null; treat as no reply.
    return parsed


def write_message(message):
    sys.stdout.write(json.dumps(message) + "\n")
    sys.stdout.flush()


def main():
    for raw_line in sys.stdin.buffer:
        line = raw_line.decode("utf-8").strip()
        if not line:
            continue
        try:
            message = json.loads(line)
        except json.JSONDecodeError as error:
            print(f"engram-bridge: ignoring invalid JSON line: {error}", file=sys.stderr)
            continue

        is_request = isinstance(message, dict) and "id" in message
        try:
            response = post_message(message)
        except Exception as error:  # HTTP down, timeout, bad payload, ...
            if is_request:
                write_message(
                    {
                        "jsonrpc": "2.0",
                        "id": message.get("id"),
                        "error": {"code": -32603, "message": f"Engram unreachable at {MCP_URL}: {error}"},
                    }
                )
            else:
                print(f"engram-bridge: notification forward failed: {error}", file=sys.stderr)
            continue

        if is_request and response is not None:
            write_message(response)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
