#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --locked -p driftwillow-mobile
target_dir=$(cargo metadata --locked --offline --no-deps --format-version 1 | python3 -c 'import json,sys;print(json.load(sys.stdin)["target_directory"])')
jdk=${JAVA_HOME:-$(dirname "$(dirname "$(readlink -f "$(command -v javac)")")")}
kotlin=${KOTLINC:-kotlinc}
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
cc -std=c11 -Wall -Wextra -Werror -shared -fPIC -I "$jdk/include" -I "$jdk/include/linux" -I crates/mobile/include clients/android/src/main/cpp/native_island.c -L "$target_dir/debug" -Wl,-rpath,"$target_dir/debug" -ldriftwillow_mobile -o "$tmp/libdriftwillow_jni.so"
"$kotlin" -Werror -jvm-target 17 clients/android/src/main/java/org/intrepion/driftwillow/IslandSession.kt clients/android/src/main/java/org/intrepion/driftwillow/DrawPlanner.kt clients/android/src/main/java/org/intrepion/driftwillow/IslandFeedback.kt clients/android/tests/KotlinHost.kt -include-runtime -d "$tmp/host.jar"
java --enable-native-access=ALL-UNNAMED -Djava.library.path="$tmp" -jar "$tmp/host.jar"
