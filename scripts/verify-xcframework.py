#!/usr/bin/env python3
"""Check real architectures and every object file's Mach-O deployment version."""

import pathlib
import plistlib
import re
import subprocess
import sys

EXPECTED = {
    ("macos", ""): ({"arm64", "x86_64"}, (12, 0)),
    ("ios", ""): ({"arm64"}, (15, 0)),
    ("ios", "simulator"): ({"arm64", "x86_64"}, (15, 0)),
    ("ios", "maccatalyst"): ({"arm64", "x86_64"}, (15, 0)),
    ("tvos", ""): ({"arm64"}, (15, 0)),
    ("tvos", "simulator"): ({"arm64", "x86_64"}, (15, 0)),
    ("watchos", ""): ({"arm64", "arm64_32", "armv7k"}, (8, 0)),
    ("watchos", "simulator"): ({"arm64", "x86_64"}, (8, 0)),
    ("xros", ""): ({"arm64"}, (1, 0)),
    ("xros", "simulator"): ({"arm64"}, (1, 0)),
}


def verify(path: pathlib.Path) -> None:
    with (path / "Info.plist").open("rb") as handle:
        entries = plistlib.load(handle)["AvailableLibraries"]
    seen = set()
    for entry in entries:
        key = (entry["SupportedPlatform"], entry.get("SupportedPlatformVariant", ""))
        assert key not in seen, f"Duplicate platform slice: {key}"
        seen.add(key)
        architectures, floor = EXPECTED[key]
        assert set(entry["SupportedArchitectures"]) == architectures, entry
        library = path / entry["LibraryIdentifier"] / entry["LibraryPath"]
        headers = path / entry["LibraryIdentifier"] / entry["HeadersPath"]
        assert (headers / "module.modulemap").is_file(), f"Missing discoverable Clang module map: {headers}"
        for arch in sorted(architectures):
            actual_arches = subprocess.check_output(["xcrun", "lipo", "-archs", str(library)], text=True).split()
            assert set(actual_arches) == architectures, (library, actual_arches)
            output = subprocess.check_output(["xcrun", "otool", "-arch", arch, "-l", str(library)], text=True)
            versions = [
                tuple(int(part) for part in value.split(".")) + (0,) * (3 - len(value.split(".")))
                for value in re.findall(r"^\s+(?:minos|version) (\d+(?:\.\d+)*)$", output, re.MULTILINE)
            ]
            assert versions, f"No Mach-O deployment commands: {library} ({arch})"
            # Full arm64 watch hardware starts at watchOS 26 in this Rust target.
            # watchOS 8 is served by armv7k and arm64_32, both verified separately.
            allowed = (26, 0) if key == ("watchos", "") and arch == "arm64" else floor
            maximum = max(versions)
            assert maximum <= (*allowed, 0), f"{key} {arch}: requires {maximum}, expected <= {allowed}"
            print(f"{entry['LibraryIdentifier']} {arch}: max deployment {'.'.join(map(str, maximum))}")
    assert seen == set(EXPECTED), f"Missing platforms: {set(EXPECTED) - seen}"
    print("Verified all 10 platform slices, architectures and deployment versions.")


if __name__ == "__main__":
    verify(pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else "Artifacts/ZDNucleo.xcframework"))
