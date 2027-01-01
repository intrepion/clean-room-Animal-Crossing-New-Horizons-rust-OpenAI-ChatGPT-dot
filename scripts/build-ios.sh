#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
[[ $(uname -s) == Darwin ]] || { echo "An Apple Xcode host is required."; exit 1; }
sdk=$(xcrun --sdk iphoneos --show-sdk-path)
export SDKROOT="$sdk"
export IPHONEOS_DEPLOYMENT_TARGET=17.0
cargo rustc --locked -p driftwillow-mobile --release --lib --target aarch64-apple-ios --crate-type staticlib
target_dir=$(cargo metadata --locked --offline --no-deps --format-version 1 | python3 -c 'import json,sys;print(json.load(sys.stdin)["target_directory"])')
out="$PWD/clients/ios/build/Driftwillow.app"
mkdir -p "$out"
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
cp "$target_dir/aarch64-apple-ios/release/libdriftwillow_mobile.a" "$scratch/"
xcrun --sdk iphoneos metal -c clients/ios/App/Island.metal -o "$scratch/island.air"
xcrun --sdk iphoneos metallib "$scratch/island.air" -o "$out/default.metallib"
xcrun --sdk iphoneos swiftc -swift-version 6 -O -target arm64-apple-ios17.0 -sdk "$sdk" \
    -I crates/mobile/include -L "$scratch" -l driftwillow_mobile \
    clients/ios/Sources/DriftwillowNative/IslandSession.swift clients/ios/Sources/DriftwillowNative/IslandMenus.swift \
    clients/ios/App/IslandMetalRenderer.swift clients/ios/App/DriftwillowApp.swift \
    -framework SwiftUI -framework MetalKit -framework Metal -framework UIKit -framework QuartzCore -framework GameController \
    -o "$out/Driftwillow"
python3 - "$out/Info.plist" <<'PY'
import plistlib,re,sys
version=re.search(r'^version = "(0\.\d+\.0)"$',open('Cargo.toml').read(),re.M).group(1)
info={
 "CFBundleDevelopmentRegion":"en","CFBundleExecutable":"Driftwillow","CFBundleIdentifier":"org.intrepion.driftwillow",
 "CFBundleInfoDictionaryVersion":"6.0","CFBundleName":"Driftwillow","CFBundleDisplayName":"Driftwillow",
 "CFBundlePackageType":"APPL","CFBundleShortVersionString":version,"CFBundleVersion":str(1000000+int(version.split(".")[1])),
 "LSRequiresIPhoneOS":True,"MinimumOSVersion":"17.0","UILaunchScreen":{},
 "UISupportedInterfaceOrientations":["UIInterfaceOrientationPortrait","UIInterfaceOrientationLandscapeLeft","UIInterfaceOrientationLandscapeRight"],
 "UIDeviceFamily":[1,2],
}
with open(sys.argv[1],"wb") as f: plistlib.dump(info,f)
PY
file "$out/Driftwillow"
test -s "$out/default.metallib"
xcrun otool -l "$out/Driftwillow" | grep -A5 LC_BUILD_VERSION
echo 'Unsigned native iOS build candidate (not installable without signing):' "$out"
