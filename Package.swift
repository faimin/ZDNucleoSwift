// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "ZDNucleo",
    platforms: [
        .iOS(.v15),
        .macOS(.v12),
        .tvOS(.v15),
        .watchOS(.v8),
        .macCatalyst(.v15),
        .visionOS(.v1),
    ],
    products: [
        .library(name: "ZDNucleo", targets: ["ZDNucleo"]),
    ],
    targets: [
        // Build this artifact with scripts/build-xcframework.sh before resolving.
        .binaryTarget(name: "ZDNucleoFFIBinary", path: "Artifacts/ZDNucleo.xcframework"),
        .target(
            name: "ZDNucleoFFI",
            dependencies: ["ZDNucleoFFIBinary"],
            publicHeadersPath: "include"
        ),
        .target(name: "ZDNucleo", dependencies: ["ZDNucleoFFI"]),
        .testTarget(name: "ZDNucleoTests", dependencies: ["ZDNucleo"]),
    ]
)
