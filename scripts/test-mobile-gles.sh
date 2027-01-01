#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --offline --locked -p driftwillow-mobile
scratch=$(mktemp -d); trap 'rm -rf "$scratch"' EXIT
cc -std=c11 -Wall -Wextra -Werror -I crates/mobile/include clients/android/tests/GlesHost.c -L target/debug -Wl,-rpath,"$PWD/target/debug" -ldriftwillow_mobile -lEGL -lGLESv2 -o "$scratch/gles-host"
EGL_PLATFORM=surfaceless "$scratch/gles-host" clients/android/src/main/assets/island.vert clients/android/src/main/assets/island.frag web/tests/fixtures/dw36-cottage.hex
