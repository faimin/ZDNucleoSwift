#!/usr/bin/env python3
"""Choose an available iPhone on the newest installed iOS runtime."""

import json
import re
import subprocess
import sys

payload = json.loads(subprocess.check_output(["xcrun", "simctl", "list", "devices", "available", "--json"]))
candidates = []
for runtime, devices in payload["devices"].items():
    version = re.search(r"\.iOS-(\d+)-(\d+)(?:-(\d+))?$", runtime)
    if not version:
        continue
    for device in devices:
        if device.get("isAvailable", False) and device["name"].startswith("iPhone"):
            os_version = tuple(int(value or 0) for value in version.groups())
            model = tuple(int(value) for value in re.findall(r"\d+", device["name"]))
            candidates.append((os_version, device.get("state") == "Booted", model, device["name"], device["udid"]))
if not candidates:
    sys.exit("No available iPhone simulator. Install an iOS runtime in Xcode Settings > Platforms.")
print(max(candidates)[-1])
