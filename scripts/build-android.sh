#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
: "${ANDROID_HOME:?Set ANDROID_HOME to an installed, accepted Android SDK}"
revision="${ANDROID_NDK_REVISION:-30.0.16248370}"
api="${ANDROID_COMPILE_SDK:-37}"
ndk="${ANDROID_NDK_HOME:-$ANDROID_HOME/ndk/$revision}"
case "$(uname -s):$(uname -m)" in
 Linux:x86_64) host=linux-x86_64;;
 Darwin:*) host=darwin-x86_64;;
 *) printf 'NDK r30 stable does not provide this host toolchain; use an approved x64 Linux or Mac host.\n' >&2; exit 1;;
esac
toolchain="$ndk/toolchains/llvm/prebuilt/$host/bin"
printf "Selected NDK: %s (expected revision %s)\n" "$ndk" "$revision"
test -f "$ndk/source.properties" || { echo "Missing NDK source.properties" >&2; exit 1; }
grep '^Pkg.Revision' "$ndk/source.properties"
grep -Fx "Pkg.Revision = $revision" "$ndk/source.properties"
target_dir=$(cargo metadata --locked --offline --no-deps --format-version 1 | python3 -c 'import json,sys;print(json.load(sys.stdin)["target_directory"])')
for entry in 'aarch64-linux-android:arm64-v8a' 'x86_64-linux-android:x86_64'; do
    target="${entry%%:*}"; abi="${entry##*:}"
    linker="$toolchain/${target}26-clang"
    test -x "$linker"
    env_name="CARGO_TARGET_${target^^}_LINKER"; env_name="${env_name//-/_}"
    env "$env_name=$linker" cargo build --locked --release -p driftwillow-mobile --target "$target"
    out="clients/android/src/main/jniLibs/$abi"
    mkdir -p "$out"
    cp "$target_dir/$target/release/libdriftwillow_mobile.so" "$out/"
    "$linker" -std=c11 -Wall -Wextra -Werror -shared -fPIC -Wl,--no-undefined \
        -I crates/mobile/include clients/android/src/main/cpp/native_island.c \
        -L "$out" -ldriftwillow_mobile -o "$out/libdriftwillow_jni.so"
done
cd clients/android
"${GRADLE:-gradle}" --no-daemon assembleDebug "-PdriftwillowCompileSdk=$api" "-PdriftwillowNdk=$revision"
