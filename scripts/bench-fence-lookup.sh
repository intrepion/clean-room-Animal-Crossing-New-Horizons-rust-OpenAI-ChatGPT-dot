#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
build=$(mktemp -d)
trap 'rm -rf "$build"' EXIT
echo "Revision: $(git rev-parse HEAD)"
rustc --version
sha256sum crates/world/src/fence.rs web/tests/fixtures/fence-site.hex
rustc --edition 2024 -C opt-level=3 --crate-name driftwillow_world --crate-type rlib crates/world/src/lib.rs -o "$build/libdriftwillow_world.rlib"
rustc --edition 2024 -C opt-level=3 --extern driftwillow_world="$build/libdriftwillow_world.rlib" scripts/bench-fence-lookup.rs -o "$build/bench"
for _ in 1 2 3;do "$build/bench" web/tests/fixtures/fence-site.hex;done
