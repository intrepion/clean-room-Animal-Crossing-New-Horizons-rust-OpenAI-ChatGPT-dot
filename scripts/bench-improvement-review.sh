#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
rustc --edition 2024 -C opt-level=3 --crate-name driftwillow_world --crate-type rlib crates/world/src/lib.rs -o "$tmp/libdriftwillow_world.rlib"
rustc --edition 2024 -C opt-level=3 --cfg optimized --extern driftwillow_world="$tmp/libdriftwillow_world.rlib" scripts/bench-improvement-review.rs -o "$tmp/bench"
"$tmp/bench"
