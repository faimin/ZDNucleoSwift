#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
DEVICE="${IOS_SIMULATOR_ID:-$(python3 scripts/ios-simulator.py)}"
xcodebuild -quiet test -scheme ZDNucleo -destination "id=$DEVICE" \
    -derivedDataPath "$ROOT/build/ios-tests" \
    -parallel-testing-enabled NO CODE_SIGNING_ALLOWED=NO
