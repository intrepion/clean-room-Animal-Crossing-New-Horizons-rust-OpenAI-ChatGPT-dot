#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
scratch=$(mktemp -d); trap 'rm -rf "$scratch"' EXIT
export DRIFTWILLOW_INTERCHANGE="$scratch"
cargo build --locked --release --target wasm32-unknown-unknown -p driftwillow-wasm
DRIFTWILLOW_INTERCHANGE_PHASE=web-export node --test --test-name-pattern="portable interchange" web/tests/world.test.mjs
DRIFTWILLOW_INTERCHANGE_PHASE=desktop-export cargo test --locked -p driftwillow-desktop --test portable_interchange portable_interchange_canonical_developed_island
bash scripts/test-mobile-swift.sh
bash scripts/test-mobile-kotlin.sh
cmp "$scratch/android.driftwillow" "$scratch/ios.driftwillow"
DRIFTWILLOW_INTERCHANGE_PHASE=desktop-verify cargo test --locked -p driftwillow-desktop --test portable_interchange portable_interchange_canonical_developed_island
DRIFTWILLOW_INTERCHANGE_PHASE=web-verify node --test --test-name-pattern="portable interchange" web/tests/world.test.mjs
echo "Developed island: web -> desktop -> Android/Swift hosts -> desktop/web exact canonical interchange verified"
