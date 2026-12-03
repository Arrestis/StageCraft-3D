#!/usr/bin/env bash
# Copyright (C) 2026 Doug Rumble
# SPDX-License-Identifier: GPL-3.0-only
#
# Local release check (works offline once the crates have been downloaded once):
#   scripts/check.sh
# Tests (show-control state machine, OSC bridge, app, manual tool), a release build and the
# PDF manual. Set STAGECRAFT_ONLINE=1 to let cargo download.
set -euo pipefail
cd "$(dirname "$0")/.."
off="--offline"; [[ -n "${STAGECRAFT_ONLINE:-}" ]] && off=""
echo "== Tests (all crates)";        cargo test --workspace $off
echo "== Show-control engine tests"; cargo test -p stagecraft-showcontrol $off
echo "== Release build";             cargo build --release $off
echo "== PDF manual";                cargo run -p stagecraft-manual --release $off
echo
echo "All good for version $(grep -m1 -E '^version[[:space:]]*=' Cargo.toml | cut -d'"' -f2)."
