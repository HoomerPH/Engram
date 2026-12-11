# Post-build Authenticode signing for the Windows bundle.
# Requires a code-signing certificate (OV/EV) in the current-user or
# machine store. Usage:
#   $env:ENGRAM_SIGNING_THUMBPRINT = "<cert thumbprint>"
#   desktop/scripts/sign.ps1
# Optional: -TimestampUrl http://timestamp.digicert.com  -SkipVerify
param(
  [string]$Thumbprint = $env:ENGRAM_SIGNING_THUMBPRINT,
  [string]$TimestampUrl = "http://timestamp.digicert.com",
  [switch]$SkipVerify
)
$ErrorActionPreference = "Stop"
if (-not $Thumbprint) {
  throw "Set ENGRAM_SIGNING_THUMBPRINT to your code-signing certificate thumbprint (see desktop/README.md)."
}
$signtool = Get-ChildItem "C:\Program Files (x86)\Windows Kits\10\bin" -Recurse -Filter signtool.exe |
  Where-Object { $_.FullName -match '\\x64\\signtool\.exe$' } |
  Sort-Object FullName -Descending | Select-Object -First 1 -ExpandProperty FullName
if (-not $signtool) { throw "signtool.exe not found (install the Windows SDK)." }
$repo = Resolve-Path (Join-Path $PSScriptRoot '../..')
$files = @(
  (Join-Path $repo 'desktop/src-tauri/target/release/bundle/nsis/Engram_0.1.0_x64-setup.exe'),
  (Join-Path $repo 'desktop/src-tauri/target/release/engram-desktop.exe'),
  (Join-Path $repo 'desktop/src-tauri/binaries/engram-x86_64-pc-windows-msvc.exe')
) | Where-Object { Test-Path $_ }
foreach ($file in $files) {
  Write-Host "Signing $file"
  & $signtool sign /fd SHA256 /sha1 $Thumbprint /tr $TimestampUrl /td SHA256 $file
  if ($LASTEXITCODE -ne 0) { throw "signtool sign failed for $file" }
  if (-not $SkipVerify) {
    & $signtool verify /pa $file
    if ($LASTEXITCODE -ne 0) { Write-Warning "verify failed for $file (expected for self-signed certs)"; }
  }
}
Write-Host "Done."
