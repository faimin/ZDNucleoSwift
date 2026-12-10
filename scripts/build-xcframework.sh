#!/usr/bin/env bash
# Builds actual Rust slices, then combines only compatible architectures.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
source "$ROOT/scripts/versions.sh"
PLATFORM="all"
PROFILE="release"
while [[ $# -gt 0 ]]; do
    case "$1" in
        --host) PLATFORM="host"; shift ;;
        --platform) PLATFORM="${2:?missing platform}"; shift 2 ;;
        --debug) PROFILE="debug"; shift ;;
        *) echo "Usage: $0 [--host | --platform macos|ios|catalyst|tvos|watchos|visionos] [--debug]" >&2; exit 2 ;;
    esac
done
case "$PLATFORM" in all|host|macos|ios|catalyst|tvos|watchos|visionos) ;; *) echo "Unknown platform: $PLATFORM" >&2; exit 2 ;; esac

"$ROOT/scripts/generate-bindings.sh"
STAGING="$(mktemp -d "$ROOT/rust/dist/xcframework.XXXXXX")"
trap 'rm -rf "$STAGING"' EXIT
mkdir -p "$STAGING/Headers/zd_nucleo" "$ROOT/Artifacts"
cp "$ROOT/Sources/ZDNucleoFFI/include/ffi.h" "$STAGING/Headers/zd_nucleo/zd_nucleo.h"
# Use Clang's discovery filename so consumers of the static-library slices can
# import ZDNucleoFFI through the XCFramework's propagated header search paths.
cat > "$STAGING/Headers/module.modulemap" <<'MODULEMAP'
module ZDNucleoFFI {
    header "zd_nucleo/zd_nucleo.h"
    export *
}
MODULEMAP

cd "$ROOT/rust"
CARGO_FLAGS=(--lib --locked --target-dir "$ROOT/rust/target")
[[ "$PROFILE" == "release" ]] && CARGO_FLAGS+=(--release)
XC_ARGS=()

build_slice() {
    local group="$1" deployment_var="$2" deployment_min="$3"
    shift 3
    local libraries=()
    local target toolchain
    mkdir -p "$STAGING/$group"
    for target in "$@"; do
        toolchain="$RUST_TOOLCHAIN"
        local target_min="$deployment_min"
        [[ "$target" == "aarch64-apple-watchos" ]] && target_min="26.0"
        local extra=(--target "$target")
        case "$target" in
            armv7k-apple-watchos|arm64_32-apple-watchos|x86_64-apple-watchos-sim|x86_64-apple-tvos)
                toolchain="$WATCH_RUST_TOOLCHAIN"
                extra+=(-Z build-std=std,panic_abort)
                ;;
            *) rustup target add --toolchain "$toolchain" "$target" ;;
        esac
        echo "Building $target ($deployment_var=$target_min; $toolchain)"
        env "$deployment_var=$target_min" cargo "+$toolchain" build \
            "${CARGO_FLAGS[@]}" "${extra[@]}"
        libraries+=("$ROOT/rust/target/$target/$PROFILE/libzd_nucleo.a")
    done
    if [[ ${#libraries[@]} -eq 1 ]]; then
        cp "${libraries[0]}" "$STAGING/$group/libzd_nucleo.a"
    else
        xcrun lipo -create "${libraries[@]}" -output "$STAGING/$group/libzd_nucleo.a"
    fi
    XC_ARGS+=(-library "$STAGING/$group/libzd_nucleo.a" -headers "$STAGING/Headers")
}

if [[ "$PLATFORM" == "all" || "$PLATFORM" == "watchos" || "$PLATFORM" == "tvos" ]]; then
    rustup toolchain install "$WATCH_RUST_TOOLCHAIN" --profile minimal --component rust-src
fi
if [[ "$PLATFORM" == "host" ]]; then
    HOST_TARGET="$(rustc "+$RUST_TOOLCHAIN" -vV | sed -n 's/^host: //p')"
    build_slice macos MACOSX_DEPLOYMENT_TARGET 12.0 "$HOST_TARGET"
fi
if [[ "$PLATFORM" == "all" || "$PLATFORM" == "macos" ]]; then
    build_slice macos MACOSX_DEPLOYMENT_TARGET 12.0 aarch64-apple-darwin x86_64-apple-darwin
fi
if [[ "$PLATFORM" == "all" || "$PLATFORM" == "ios" ]]; then
    build_slice ios IPHONEOS_DEPLOYMENT_TARGET 15.0 aarch64-apple-ios
    build_slice ios-simulator IPHONEOS_DEPLOYMENT_TARGET 15.0 aarch64-apple-ios-sim x86_64-apple-ios
fi
if [[ "$PLATFORM" == "all" || "$PLATFORM" == "catalyst" ]]; then
    build_slice catalyst IPHONEOS_DEPLOYMENT_TARGET 15.0 aarch64-apple-ios-macabi x86_64-apple-ios-macabi
fi
if [[ "$PLATFORM" == "all" || "$PLATFORM" == "tvos" ]]; then
    build_slice tvos TVOS_DEPLOYMENT_TARGET 15.0 aarch64-apple-tvos
    build_slice tvos-simulator TVOS_DEPLOYMENT_TARGET 15.0 aarch64-apple-tvos-sim x86_64-apple-tvos
fi
if [[ "$PLATFORM" == "all" || "$PLATFORM" == "watchos" ]]; then
    # Preserve the older arm64_32 and armv7k device ABIs for watchOS 8.
    # Full arm64's Rust/Apple ABI requires watchOS 26; the older ABIs retain 8.0.
    build_slice watchos WATCHOS_DEPLOYMENT_TARGET 8.0 armv7k-apple-watchos arm64_32-apple-watchos aarch64-apple-watchos
    build_slice watchos-simulator WATCHOS_DEPLOYMENT_TARGET 8.0 aarch64-apple-watchos-sim x86_64-apple-watchos-sim
fi
if [[ "$PLATFORM" == "all" || "$PLATFORM" == "visionos" ]]; then
    build_slice visionos XROS_DEPLOYMENT_TARGET 1.0 aarch64-apple-visionos
    build_slice visionos-simulator XROS_DEPLOYMENT_TARGET 1.0 aarch64-apple-visionos-sim
fi

xcodebuild -create-xcframework "${XC_ARGS[@]}" -output "$STAGING/ZDNucleo.xcframework"
# Replace only a completed, generated artifact; failed builds keep the previous one.
rm -rf "$ROOT/Artifacts/ZDNucleo.xcframework"
mv "$STAGING/ZDNucleo.xcframework" "$ROOT/Artifacts/ZDNucleo.xcframework"
echo "Built Artifacts/ZDNucleo.xcframework ($PLATFORM, $PROFILE)."
