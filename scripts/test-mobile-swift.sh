#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --locked -p driftwillow-mobile
target_dir=$(cargo metadata --locked --offline --no-deps --format-version 1 | python3 -c 'import json,sys;print(json.load(sys.stdin)["target_directory"])')
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
swiftc -swift-version 6 -warnings-as-errors -I crates/mobile/include -L "$target_dir/debug" -l driftwillow_mobile -Xlinker -rpath -Xlinker "$target_dir/debug" clients/ios/Sources/DriftwillowNative/IslandSession.swift clients/ios/Sources/DriftwillowNative/IslandMenus.swift clients/ios/Tests/SwiftHost.swift -o "$tmp/host"
"$tmp/host"
