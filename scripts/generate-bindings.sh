#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
source "$ROOT/scripts/versions.sh"
if [[ "${1:-}" != "" && "${1:-}" != "--check" ]]; then
    echo "Usage: $0 [--check]" >&2
    exit 2
fi
if [[ "$(boltffi --version)" != "boltffi $BOLTFFI_VERSION" ]]; then
    echo "Install the pinned generator: cargo install boltffi_cli --version $BOLTFFI_VERSION --locked" >&2
    exit 1
fi

mkdir -p "$ROOT/rust/dist"
STAGING="$(mktemp -d "$ROOT/rust/dist/bindings.XXXXXX")"
trap 'rm -rf "$STAGING"' EXIT
cd "$ROOT/rust"
boltffi generate swift --deny-skipped -o "$STAGING"

SWIFT_FILE="$ROOT/Sources/ZDNucleo/Generated/ZdNucleoBoltFFI.swift"
HEADER_FILE="$ROOT/Sources/ZDNucleoFFI/include/ffi.h"
if [[ "${1:-}" == "--check" ]]; then
    diff -u "$SWIFT_FILE" "$STAGING/ZdNucleoBoltFFI.swift"
    diff -u "$HEADER_FILE" "$STAGING/boltffi.h"
    echo "Generated Swift/C bindings are up to date."
else
    mkdir -p "$(dirname "$SWIFT_FILE")" "$(dirname "$HEADER_FILE")"
    cp "$STAGING/ZdNucleoBoltFFI.swift" "$SWIFT_FILE"
    cp "$STAGING/boltffi.h" "$HEADER_FILE"
fi
