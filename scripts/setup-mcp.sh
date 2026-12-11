#!/usr/bin/env bash
# Configure MCP harnesses to talk to a running Engram server.
# Usage: scripts/setup-mcp.sh [harness[,harness...]] [--dry-run]
set -euo pipefail
HARNESS="${1:-all}"
SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
PYTHON_BIN="$(command -v python3 || command -v python)"
if [ -z "$PYTHON_BIN" ]; then
  echo "Python 3 not found on PATH (needed for the stdio bridge and this setup script)." >&2
  exit 1
fi
exec "$PYTHON_BIN" "$SCRIPT_DIR/mcp_setup.py" --harness "$HARNESS" "${@:2}"
