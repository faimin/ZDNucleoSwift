#!/usr/bin/env bash
# Compile the actual SwiftPM product on each declared platform.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

watchos_baseline() {
    local sdk arch
    sdk="$(xcrun --sdk watchos --show-sdk-path)"
    mkdir -p "$ROOT/build/watchos8"
    # The compiler can still emit the original deployment target even when
    # Xcode's project validator no longer permits selecting it in a build.
    for arch in armv7k arm64_32; do
        xcrun swiftc -swift-version 6 -parse-as-library -whole-module-optimization \
            -emit-object -module-name ZDNucleo -target "$arch-apple-watchos8.0" \
            -sdk "$sdk" -I "$ROOT/Sources/ZDNucleoFFI/include" \
            "$ROOT/Sources/ZDNucleo/Generated/ZdNucleoBoltFFI.swift" \
            "$ROOT/Sources/ZDNucleo/ZDNucleo.swift" -o "$ROOT/build/watchos8/ZDNucleo-$arch.o"
        echo "Swift source compiles at the watchOS 8 baseline ($arch)."
    done
}

if [[ "${1:-}" == "--watchos-baseline" ]]; then
    watchos_baseline
    exit
fi

build() {
    local name="$1" destination="$2" deployment="$3"
    xcodebuild -quiet build -scheme ZDNucleo -destination "$destination" \
        -derivedDataPath "$ROOT/build/$name" "$deployment" CODE_SIGNING_ALLOWED=NO
}

build macos 'generic/platform=macOS' MACOSX_DEPLOYMENT_TARGET=12.0
build ios 'generic/platform=iOS' IPHONEOS_DEPLOYMENT_TARGET=15.0
build ios-simulator 'generic/platform=iOS Simulator' IPHONEOS_DEPLOYMENT_TARGET=15.0
build catalyst 'generic/platform=macOS,variant=Mac Catalyst' IPHONEOS_DEPLOYMENT_TARGET=15.0
build tvos 'generic/platform=tvOS' TVOS_DEPLOYMENT_TARGET=15.0
build tvos-simulator 'generic/platform=tvOS Simulator' TVOS_DEPLOYMENT_TARGET=15.0
watchos_baseline
# Modern Xcode's project validation removes old deployment versions and armv7k.
# Check source at 8.0 above, Rust objects at 8.0 separately, and the current SDK
# integration using the SDK's supported floor. This does not change Package.swift.
WATCH_SDK="$(xcrun --sdk watchos --show-sdk-path)"
WATCH_BUILD_MIN="$(python3 -c 'import json,sys; d=json.load(open(sys.argv[1])); print(max(("8.0", d["SupportedTargets"]["watchos"]["MinimumDeploymentTarget"]), key=lambda s: tuple(map(int,s.split(".")))))' "$WATCH_SDK/SDKSettings.json")"
echo "Xcode project smoke checks use watchOS $WATCH_BUILD_MIN (SDK validation floor)."
xcodebuild -quiet build -scheme ZDNucleo -destination 'generic/platform=watchOS' \
    -derivedDataPath "$ROOT/build/watchos" WATCHOS_DEPLOYMENT_TARGET="$WATCH_BUILD_MIN" \
    ARCHS=arm64_32 CODE_SIGNING_ALLOWED=NO
build watchos-simulator 'generic/platform=watchOS Simulator' "WATCHOS_DEPLOYMENT_TARGET=$WATCH_BUILD_MIN"
build visionos 'generic/platform=visionOS' XROS_DEPLOYMENT_TARGET=1.0
build visionos-simulator 'generic/platform=visionOS Simulator' XROS_DEPLOYMENT_TARGET=1.0
echo 'SwiftPM builds passed on all declared Apple platforms.'
