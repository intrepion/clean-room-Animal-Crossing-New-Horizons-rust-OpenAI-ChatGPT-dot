#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --locked --release -p driftwillow-mobile
target_dir=$(cargo metadata --locked --offline --no-deps --format-version 1 | python3 -c 'import json,sys;print(json.load(sys.stdin)["target_directory"])')
case "$(uname -s)" in
 Linux) lib=libdriftwillow_mobile.so;;
 Darwin) lib=libdriftwillow_mobile.dylib;;
 *) echo "Native benchmark uses Unix monotonic time and RSS." >&2; exit 1;;
esac
scratch=$(mktemp -d); trap 'rm -rf "$scratch"' EXIT
cc -std=c11 -O3 -Wall -Wextra -Werror -I crates/mobile/include crates/mobile/tests/benchmark_host.c -L "$target_dir/release" -Wl,-rpath,"$target_dir/release" -ldriftwillow_mobile -o "$scratch/bench"
printf 'Commit: %s\n' "$(git rev-parse HEAD)"
uname -sm
rustc -V
python3 - "$target_dir/release/$lib" <<'SIZE'
import pathlib,sys
print("release_library_bytes="+str(pathlib.Path(sys.argv[1]).stat().st_size))
SIZE
cargo tree --locked -p driftwillow-mobile --edges normal --prefix none
"$scratch/bench"
