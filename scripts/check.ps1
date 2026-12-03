# Copyright (C) 2026 Doug Rumble
# SPDX-License-Identifier: GPL-3.0-only
#
# Local release check (works offline once the crates have been downloaded once):
#   powershell -ExecutionPolicy Bypass -File scripts\check.ps1
# 1. every test (show-control state machine and sequencing, OSC bridge, app, manual tool)
# 2. a release build of the desktop app
# 3. the PDF manual
# Then build the downloadable files with packaging\build-all.ps1.
$ErrorActionPreference = "Stop"
Set-Location (Resolve-Path (Join-Path $PSScriptRoot ".."))
function Run-Step($title, [scriptblock]$cmd) {
    Write-Host "== $title" -ForegroundColor Cyan
    & $cmd
    if ($LASTEXITCODE -ne 0) { Write-Host "FAILED: $title" -ForegroundColor Red; exit 1 }
}
[string[]]$offline = @(if (-not $env:STAGECRAFT_ONLINE) { "--offline" })
Run-Step "Tests (all crates)" { cargo test --workspace @offline }
Run-Step "Show-control engine tests" { cargo test -p stagecraft-showcontrol @offline }
Run-Step "Release build" { cargo build --release @offline }
Run-Step "PDF manual" { cargo run -p stagecraft-manual --release @offline }
$v = (Select-String -Path Cargo.toml -Pattern '^version\s*=\s*"([^"]+)"').Matches[0].Groups[1].Value
Write-Host ""
Write-Host "All good for version $v." -ForegroundColor Green
Write-Host "Downloadable files: powershell -ExecutionPolicy Bypass -File packaging\build-all.ps1"
