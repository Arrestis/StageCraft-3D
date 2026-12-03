# Copyright (C) 2026 Doug Rumble
# SPDX-License-Identifier: GPL-3.0-only
#
# Bumps Stagecraft 3D's version everywhere at once and starts a CHANGELOG section.
#
#   powershell -ExecutionPolicy Bypass -File scripts\bump-version.ps1 patch          0.8.0 -> 0.8.1
#   powershell -ExecutionPolicy Bypass -File scripts\bump-version.ps1 minor          0.8.1 -> 0.9.0
#   powershell -ExecutionPolicy Bypass -File scripts\bump-version.ps1 major          0.9.0 -> 1.0.0
#   powershell -ExecutionPolicy Bypass -File scripts\bump-version.ps1 minor -Pre beta.1   -> 0.9.0-beta.1
#   powershell -ExecutionPolicy Bypass -File scripts\bump-version.ps1 1.2.3          set it exactly
#
# Updates: Cargo.toml ([workspace.package] version, used by every crate), Cargo.lock,
# packaging/windows/stagecraft.rc, any package.json / tauri.conf.json in the project, and
# adds "## v<version> – <date>" to CHANGELOG.md with the commit subjects since the last tag.
param(
    [Parameter(Mandatory = $true, Position = 0)][string]$Part,
    [string]$Pre = ""
)
$ErrorActionPreference = "Stop"
$root = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
Set-Location $root
$utf8 = New-Object System.Text.UTF8Encoding $false
function Read-Text($p) { [System.IO.File]::ReadAllText((Join-Path $root $p), $utf8) }
function Write-Text($p, $t) { [System.IO.File]::WriteAllText((Join-Path $root $p), $t, $utf8) }

$cargo = Read-Text "Cargo.toml"
$m = [regex]::Match($cargo, '(?m)^version\s*=\s*"([^"]+)"')
if (-not $m.Success) { throw "No version line in Cargo.toml" }
$old = $m.Groups[1].Value
$core = ($old -split '-')[0]
$n = $core.Split('.') | ForEach-Object { [int]$_ }
switch ($Part) {
    "patch" { if ($old -match '-') { $new = $core } else { $new = "$($n[0]).$($n[1]).$($n[2] + 1)" } }
    "minor" { $new = "$($n[0]).$($n[1] + 1).0" }
    "major" { $new = "$($n[0] + 1).0.0" }
    default {
        if ($Part -notmatch '^\d+\.\d+\.\d+(-[0-9A-Za-z.]+)?$') { throw "Use patch, minor, major or a version like 1.2.3" }
        $new = $Part
    }
}
if ($Pre) { $new = "$(($new -split '-')[0])-$Pre" }
Write-Host "Version $old -> $new"

# Cargo.toml: only the first version line (the workspace version).
$cargo = $cargo.Substring(0, $m.Groups[1].Index) + $new + $cargo.Substring($m.Groups[1].Index + $m.Groups[1].Length)
Write-Text "Cargo.toml" $cargo

# Windows program details: numbers only (no pre-release part).
$nums = (($new -split '-')[0]).Split('.')
$rc = Read-Text "packaging\windows\stagecraft.rc"
$rc = [regex]::Replace($rc, '(FILEVERSION|PRODUCTVERSION) \d+,\d+,\d+,\d+', "`$1 $($nums[0]),$($nums[1]),$($nums[2]),0")
$rc = [regex]::Replace($rc, '("(FileVersion|ProductVersion)", ")[^"]*(")', "`${1}$new`${3}")
Write-Text "packaging\windows\stagecraft.rc" $rc

# Desktop / web config files, if the project has any.
Get-ChildItem -Recurse -File -Include package.json, tauri.conf.json -ErrorAction SilentlyContinue |
    Where-Object { $_.FullName -notmatch '\\(target|vendor|node_modules|\.tools|releases|dist)\\' } |
    ForEach-Object {
        $t = [System.IO.File]::ReadAllText($_.FullName, $utf8)
        $t = ([regex]'"version"\s*:\s*"[^"]*"').Replace($t, "`"version`": `"$new`"", 1)
        [System.IO.File]::WriteAllText($_.FullName, $t, $utf8)
        Write-Host "  updated $($_.FullName)"
    }

# CHANGELOG: a new section with the commits since the last tag.
$last = (git describe --tags --abbrev=0 2>$null)
$range = if ($last) { "$last..HEAD" } else { "HEAD" }
$subjects = @(git log $range --pretty=format:"- %s" 2>$null | Where-Object { $_ -and $_ -notmatch '^- Merge ' })
if ($subjects.Count -eq 0) { $subjects = @("- (describe the changes)") }
$date = Get-Date -Format "yyyy-MM-dd"
$log = Read-Text "CHANGELOG.md"
if ($log -notmatch "## v$([regex]::Escape($new)) ") {
    $section = "## v$new $([char]0x2013) $date`n`n" + ($subjects -join "`n") + "`n`n"
    $log = [regex]::Replace($log, '^(# Changelog\r?\n\r?\n)', "`$1$section", 1)
    Write-Text "CHANGELOG.md" $log
}

# Cargo.lock follows the new version (works offline).
$ErrorActionPreference = "Continue"
cmd /c "cargo update --workspace --offline >NUL 2>&1"
if ($LASTEXITCODE -ne 0) { cmd /c "cargo metadata --format-version 1 --offline >NUL 2>&1" }

Write-Host ""
Write-Host "Done. Next:" -ForegroundColor Green
Write-Host "  1. Edit the new CHANGELOG.md section into plain sentences."
Write-Host "  2. powershell -ExecutionPolicy Bypass -File scripts\check.ps1"
Write-Host "  3. git add -A; git commit -m `"Stagecraft 3D v$new`"; git tag -a v$new -m `"Stagecraft 3D v$new`"; git push origin main --follow-tags"
