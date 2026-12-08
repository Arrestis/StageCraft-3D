#!/usr/bin/env bash
# Copyright (C) 2026 Doug Rumble
# SPDX-License-Identifier: GPL-3.0-only
#
# Every earlier version of Stagecraft 3D stays available. This lists them, shows what is in one,
# or rebuilds one from its git tag in a separate folder (nothing in this checkout changes).
#
#   scripts/previous-builds.sh list
#   scripts/previous-builds.sh inspect v0.9.0
#   scripts/previous-builds.sh rebuild v0.9.0
#
# "rebuild" checks the tag out with `git worktree` into ../.builds/<tag>/ and runs
# `cargo build --release` there. See docs/BUILDS.md.
set -euo pipefail
cd "$(dirname "$0")/.."
root=$(pwd)
action=${1:-list}
tag=${2:-}

need_tag() {
    [ -n "$tag" ] || { echo "Name a version, e.g. v0.9.0 (see: previous-builds.sh list)" >&2; exit 1; }
    git rev-parse -q --verify "refs/tags/$tag" >/dev/null || { echo "No tag $tag. Known: $(git tag --list 'v*' | tr '\n' ' ')" >&2; exit 1; }
}

case "$action" in
    list)
        echo "Versions (git tags):"
        for t in $(git tag --list 'v*' --sort=version:refname); do
            n=0
            [ -d "releases/$t" ] && n=$(find "releases/$t" -maxdepth 1 -type f | wc -l | tr -d ' ')
            printf '%-10s %s  ready-made files in releases/%s: %s\n' "$t" "$(git log -1 --format=%ad --date=short "$t")" "$t" "$n"
        done
        echo
        if command -v gh >/dev/null; then gh release list --limit 50; else echo "(gh not installed - see https://github.com/Arrestis/StageCraft-3D/releases)"; fi
        ;;
    inspect)
        need_tag
        git show --no-patch --format='%H%n%ad%n%s' --date=iso "$tag"
        echo
        if [ -d "releases/$tag" ]; then ls -l "releases/$tag"; else echo "No releases/$tag folder (that release's files are on GitHub)."; fi
        echo "Changes in that version (CHANGELOG.md at the tag):"
        git show "$tag:CHANGELOG.md" 2>/dev/null | awk -v v="${tag#v}" '/^## /{on = index($0, v) > 0} on'
        ;;
    rebuild)
        need_tag
        dir="$(dirname "$root")/.builds/$tag"
        [ -d "$dir" ] || git worktree add --detach "$dir" "$tag"
        (cd "$dir" && cargo build --release)
        echo "Rebuilt $tag in $dir/target/release/"
        echo "Remove it later with: git worktree remove \"$dir\""
        ;;
    *)
        echo "Usage: $0 list | inspect <tag> | rebuild <tag>" >&2
        exit 1
        ;;
esac
