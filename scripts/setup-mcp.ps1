param(
  [string]$Harness = "all",
  [string]$Url = "http://localhost:8000/api/mcp",
  [switch]$DryRun
)
$ErrorActionPreference = "Stop"
$script = Join-Path $PSScriptRoot "mcp_setup.py"
$python = Get-Command python -ErrorAction SilentlyContinue
if (-not $python) { $python = Get-Command py -ErrorAction SilentlyContinue }
if (-not $python) { throw "Python 3 not found on PATH (needed for the stdio bridge and this setup script)." }
$setupArgs = @($script, "--harness", $Harness, "--url", $Url)
if ($DryRun) { $setupArgs += "--dry-run" }
& $python.Source @setupArgs
exit $LASTEXITCODE
