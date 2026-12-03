#!/usr/bin/env bash
# Copyright (C) 2026 Doug Rumble
# SPDX-License-Identifier: GPL-3.0-only
#
# Bumps Stagecraft 3D's version everywhere at once and starts a CHANGELOG section (macOS / Linux).
#
#   scripts/bump-version.sh patch            0.8.0 -> 0.8.1
#   scripts/bump-version.sh minor            0.8.1 -> 0.9.0
#   scripts/bump-version.sh major            0.9.0 -> 1.0.0
#   scripts/bump-version.sh minor beta.1     -> 0.9.0-beta.1
#   scripts/bump-version.sh 1.2.3            set it exactly
set -euo pipefail
cd "$(dirname "$0")/.."
part="${1:?patch, minor, major or a version}"
pre="${2:-}"

old=$(grep -m1 -E '^version[[:space:]]*=' Cargo.toml | cut -d'"' -f2)
core="${old%%-*}"
IFS=. read -r a b c <<<"$core"
case "$part" in
  patch) if [[ "$old" == *-* ]]; then new="$core"; else new="$a.$b.$((c + 1))"; fi ;;
  minor) new="$a.$((b + 1)).0" ;;
  major) new="$((a + 1)).0.0" ;;
  *) [[ "$part" =~ ^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.]+)?$ ]] || { echo "Use patch, minor, major or 1.2.3"; exit 1; }; new="$part" ;;
esac
[[ -n "$pre" ]] && new="${new%%-*}-$pre"
echo "Version $old -> $new"

# Portable in-place edit (GNU and BSD sed).
edit() { local f="$1"; shift; sed -E "$@" "$f" > "$f.tmp" && mv "$f.tmp" "$f"; }

# Cargo.toml: only the first version line (the workspace version).
awk -v new="$new" 'done == 0 && /^version[[:space:]]*=/ { print "version = \"" new "\""; done = 1; next } { print }' Cargo.toml > Cargo.toml.tmp && mv Cargo.toml.tmp Cargo.toml

IFS=. read -r na nb nc <<<"${new%%-*}"
edit packaging/windows/stagecraft.rc -e "s/(FILEVERSION|PRODUCTVERSION) [0-9]+,[0-9]+,[0-9]+,[0-9]+/\1 $na,$nb,$nc,0/" \
  -e "s/(\"(FileVersion|ProductVersion)\", \")[^\"]*\"/\1$new\"/"

find . \( -path ./target -o -path ./vendor -o -path ./node_modules -o -path ./.tools -o -path ./releases -o -path ./dist \) -prune -o \
  \( -name package.json -o -name tauri.conf.json \) -type f -print | while read -r f; do
  awk -v new="$new" 'done == 0 && /"version"[[:space:]]*:/ { sub(/"version"[[:space:]]*:[[:space:]]*"[^"]*"/, "\"version\": \"" new "\""); done = 1 } { print }' "$f" > "$f.tmp" && mv "$f.tmp" "$f"
  echo "  updated $f"
done

last=$(git describe --tags --abbrev=0 2>/dev/null || true)
range="${last:+$last..}HEAD"
subjects=$(git log "$range" --pretty=format:'- %s' 2>/dev/null | grep -v '^- Merge ' || true)
[[ -z "$subjects" ]] && subjects="- (describe the changes)"
if ! grep -q "^## v$new " CHANGELOG.md; then
  { echo "# Changelog"; echo; echo "## v$new – $(date +%F)"; echo; echo "$subjects"; echo; tail -n +3 CHANGELOG.md; } > CHANGELOG.md.tmp && mv CHANGELOG.md.tmp CHANGELOG.md
fi

cargo update --workspace --offline >/dev/null 2>&1 || cargo metadata --format-version 1 --offline >/dev/null 2>&1 || true

echo
echo "Done. Next:"
echo "  1. Edit the new CHANGELOG.md section into plain sentences."
echo "  2. scripts/check.sh"
echo "  3. git add -A && git commit -m \"Stagecraft 3D v$new\" && git tag -a v$new -m \"Stagecraft 3D v$new\" && git push origin main --follow-tags"
