#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --locked --release -p driftwillow-mobile
target_dir=$(cargo metadata --locked --offline --no-deps --format-version 1 | python3 -c 'import json,sys;print(json.load(sys.stdin)["target_directory"])')
scratch=$(mktemp -d); trap 'rm -rf "$scratch"' EXIT
cc -std=c11 -O3 -Wall -Wextra -Werror -I crates/mobile/include clients/android/tests/GlesHost.c -L "$target_dir/release" -Wl,-rpath,"$target_dir/release" -ldriftwillow_mobile -lEGL -lGLESv2 -o "$scratch/gles-bench"
printf 'Commit: %s\n' "$(git rev-parse HEAD)"
uname -sm
rustc -V
EGL_PLATFORM=surfaceless "$scratch/gles-bench" clients/android/src/main/assets/island.vert clients/android/src/main/assets/island.frag web/tests/fixtures/dw36-cottage.hex --benchmark
