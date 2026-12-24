// swift-tools-version: 5.9
import PackageDescription

var products: [Product] = [
    .library(name: "ATLASCore", targets: ["ATLASCore"]),
    .executable(name: "atlas", targets: ["ATLASCLI"]),
]

var targets: [Target] = [
    .target(
        name: "ATLASCore",
        path: "src/core"
    ),
    .executableTarget(
        name: "ATLASCLI",
        dependencies: ["ATLASCore"],
        path: "src/cli"
    ),
    .testTarget(
        name: "ATLASCoreTests",
        dependencies: ["ATLASCore"],
        path: "tests/core"
    ),
    .testTarget(
        name: "ATLASCLITests",
        dependencies: ["ATLASCLI"],
        path: "tests/cli"
    ),
]

#if os(macOS)
products.append(.executable(name: "ATLASApp", targets: ["ATLASApp"]))
targets.append(
    .executableTarget(
        name: "ATLASApp",
        dependencies: ["ATLASCore"],
        path: "src/app"
    )
)
targets.append(
    .testTarget(
        name: "ATLASAppTests",
        dependencies: ["ATLASApp"],
        path: "tests/app"
    )
)
#endif

let package = Package(
    name: "ATLAS",
    platforms: [
        .macOS(.v13)
    ],
    products: products,
    targets: targets
)
