#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
scratch=$(mktemp -d);trap 'rm -rf "$scratch"' EXIT
echo "base commit $(git rev-parse HEAD) ($(rustc --version))"
sha256sum crates/world/src/room.rs
rustc --edition 2024 -C opt-level=3 --crate-name driftwillow_world --crate-type rlib crates/world/src/lib.rs -o "$scratch/libdriftwillow_world.rlib"
rustc --edition 2024 -C opt-level=3 --extern driftwillow_world="$scratch/libdriftwillow_world.rlib" scripts/bench-room-placement.rs -o "$scratch/bench"
for _ in 1 2 3;do "$scratch/bench";done
