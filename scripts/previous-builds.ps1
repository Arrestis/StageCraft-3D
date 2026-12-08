# Copyright (C) 2026 Doug Rumble
# SPDX-License-Identifier: GPL-3.0-only
#
# Every earlier version of Stagecraft 3D stays available. This lists them, shows what is in one,
# or rebuilds one from its git tag in a separate folder (nothing in this checkout changes).
#
#   powershell -ExecutionPolicy Bypass -File scripts\previous-builds.ps1 list
#   powershell -ExecutionPolicy Bypass -File scripts\previous-builds.ps1 inspect v0.9.0
#   powershell -ExecutionPolicy Bypass -File scripts\previous-builds.ps1 rebuild v0.9.0
#
# "rebuild" checks the tag out with `git worktree` into ..\.builds\<tag>\ and runs
# `cargo build --release` there; the program ends up in ..\.builds\<tag>\target\release\.
# See docs/BUILDS.md.
param(
    [Parameter(Position = 0)][ValidateSet("list", "inspect", "rebuild")][string]$Action = "list",
    [Parameter(Position = 1)][string]$Tag
)
$ErrorActionPreference = "Stop"
$root = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
Set-Location $root

function Show-List {
    Write-Host "Versions (git tags):" -ForegroundColor Cyan
    git tag --list "v*" --sort=version:refname | ForEach-Object {
        $t = $_
        $date = git log -1 --format=%ad --date=short $t
        $folder = Join-Path $root "releases\$t"
        $n = if (Test-Path $folder) { @(Get-ChildItem $folder -File).Count } else { 0 }
        "{0,-10} {1}  ready-made files in releases\{0}: {2}" -f $t, $date, $n
    }
    Write-Host ""
    Write-Host "Published releases on GitHub (needs the gh tool):" -ForegroundColor Cyan
    if (Get-Command gh -ErrorAction SilentlyContinue) { gh release list --limit 50 } else { "  (gh not installed - see https://github.com/Arrestis/StageCraft-3D/releases)" }
}

function Need-Tag {
    if (-not $Tag) { throw "Name a version, e.g. v0.9.0 (see: previous-builds.ps1 list)" }
    git rev-parse -q --verify "refs/tags/$Tag" | Out-Null
    if ($LASTEXITCODE -ne 0) { throw "No tag $Tag. Known tags: $((git tag --list 'v*') -join ', ')" }
}

switch ($Action) {
    "list" { Show-List }
    "inspect" {
        Need-Tag
        git show --no-patch --format="%H%n%ad%n%s" --date=iso $Tag
        Write-Host ""
        $folder = Join-Path $root "releases\$Tag"
        if (Test-Path $folder) { Get-ChildItem $folder -File | Format-Table Name, Length } else { "No releases\$Tag folder (that release's files are on GitHub)." }
        Write-Host "Changes in that version (CHANGELOG.md at the tag):" -ForegroundColor Cyan
        $v = $Tag.TrimStart("v")
        $log = git show "${Tag}:CHANGELOG.md" 2>$null
        if ($log) {
            $on = $false
            foreach ($l in $log) {
                if ($l -match '^## ') { $on = $l -match [regex]::Escape($v) }
                if ($on) { $l }
            }
        }
    }
    "rebuild" {
        Need-Tag
        $dir = Join-Path (Split-Path $root -Parent) ".builds\$Tag"
        if (-not (Test-Path $dir)) {
            git worktree add --detach $dir $Tag
        }
        Push-Location $dir
        try { cargo build --release } finally { Pop-Location }
        Write-Host "Rebuilt $Tag in $dir\target\release\" -ForegroundColor Green
        Write-Host "Remove it later with: git worktree remove `"$dir`""
    }
}
