#!/usr/bin/env python3
"""Merge-logic tests for mcp_setup.py (Hermes YAML + Codex TOML).

    python scripts/test_mcp_setup.py
"""

import sys
import tempfile
import tomllib
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from mcp_setup import ensure_codex, ensure_hermes  # noqa: E402

URL = "http://localhost:8000/api/mcp"


def main():
    tmp = Path(tempfile.mkdtemp())

    # Hermes: replace an existing engram block, keep neighbours intact.
    yaml_path = tmp / "config.yaml"
    yaml_path.write_text(
        "model: test\n"
        "mcp_servers:\n"
        "  time:\n"
        "    command: uvx\n"
        "  engram:\n"
        "    url: http://old.invalid/mcp\n"
        "    timeout: 5\n"
        "foo: bar\n",
        encoding="utf-8",
    )
    ensure_hermes(yaml_path, URL, False)
    text = yaml_path.read_text(encoding="utf-8")
    assert "old.invalid" not in text, text
    assert "timeout: 5" not in text, text
    assert "command: uvx" in text and "time:" in text, text
    assert "foo: bar" in text, text
    assert f"url: \"{URL}\"" in text, text
    try:
        import yaml

        parsed = yaml.safe_load(text)
        assert parsed["mcp_servers"]["engram"]["url"] == URL
        assert parsed["mcp_servers"]["time"]["command"] == "uvx"
        print("hermes yaml parse OK")
    except ImportError:
        print("hermes yaml text checks OK (PyYAML not installed)")

    # Hermes: fresh file.
    fresh_yaml = tmp / "fresh.yaml"
    ensure_hermes(fresh_yaml, URL, False)
    assert "mcp_servers:" in fresh_yaml.read_text(encoding="utf-8")

    # Codex: replace engram section, keep other sections.
    toml_path = tmp / "config.toml"
    toml_path.write_text(
        "[profile.x]\n"
        "a = 1\n"
        "[mcp_servers.engram]\n"
        "url = \"http://old.invalid/mcp\"\n"
        "[mcp_servers.other]\n"
        "url = \"http://other.invalid/mcp\"\n",
        encoding="utf-8",
    )
    ensure_codex(toml_path, URL, False)
    parsed = tomllib.loads(toml_path.read_text(encoding="utf-8"))
    assert parsed["mcp_servers"]["engram"]["url"] == URL, parsed
    assert parsed["mcp_servers"]["other"]["url"] == "http://other.invalid/mcp", parsed
    assert parsed["profile"]["x"]["a"] == 1, parsed
    print("codex toml parse+merge OK")

    print("PASS: mcp_setup merge logic")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
