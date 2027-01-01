#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --locked -p driftwillow-mobile
target_dir=$(cargo metadata --locked --offline --no-deps --format-version 1 | python3 -c 'import json,sys;print(json.load(sys.stdin)["target_directory"])')
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
cc -std=c11 -Wall -Wextra -Werror -I crates/mobile/include crates/mobile/tests/native_harness.c -L "$target_dir/debug" -Wl,-rpath,"$target_dir/debug" -ldriftwillow_mobile -o "$tmp/dynamic"
"$tmp/dynamic"
cc -std=c11 -Wall -Wextra -Werror -I crates/mobile/include crates/mobile/tests/native_harness.c "$target_dir/debug/libdriftwillow_mobile.a" -ldl -lpthread -lm -o "$tmp/static"
"$tmp/static"
