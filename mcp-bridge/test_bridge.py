#!/usr/bin/env python3
"""Smoke test for the stdio bridge. Requires a running Engram server.

    python mcp-bridge/test_bridge.py

Sends initialize, a notification (must produce no reply), tools/list
and a context call through the bridge and checks the replies.
"""

import json
import os
import subprocess
import sys
from pathlib import Path

BRIDGE = Path(__file__).with_name("engram_mcp_bridge.py")


def main():
    url = os.environ.get("ENGRAM_MCP_URL", "http://localhost:8000/api/mcp")
    messages = [
        {"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {}},
        {"jsonrpc": "2.0", "method": "notifications/initialized"},
        {"jsonrpc": "2.0", "id": 2, "method": "tools/list"},
        {
            "jsonrpc": "2.0",
            "id": 3,
            "method": "tools/call",
            "params": {"name": "context", "arguments": {"task": "bridge smoke test", "scope": "global", "budget": 400}},
        },
    ]
    payload = "\n".join(json.dumps(m) for m in messages) + "\n"
    env = dict(os.environ, ENGRAM_MCP_URL=url)
    proc = subprocess.run(
        [sys.executable, str(BRIDGE)],
        input=payload,
        capture_output=True,
        text=True,
        timeout=60,
        env=env,
    )
    lines = [line for line in proc.stdout.splitlines() if line.strip()]
    responses = [json.loads(line) for line in lines]
    ids = [r.get("id") for r in responses]
    assert ids == [1, 2, 3], f"expected replies [1, 2, 3] (notification suppressed), got ids={ids} raw={lines!r} stderr={proc.stderr!r}"

    tools = responses[1]["result"]["tools"]
    names = [t["name"] for t in tools]
    assert "context" in names and "memory_write" in names, f"unexpected tool list: {names}"

    context_text = responses[2]["result"]["content"][0]["text"]
    assert responses[2]["result"].get("isError") is False, f"context call errored: {context_text}"
    print(f"PASS: bridge forwarded initialize/tools/list/tools/call via {url}; {len(names)} tools; context reply {len(context_text)} chars")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
