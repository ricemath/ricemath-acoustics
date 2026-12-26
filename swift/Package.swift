// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "RiceMathAcoustics",
    products: [
        .library(name: "RiceMathAcoustics", targets: ["RiceMathAcoustics"]),
        .executable(name: "RiceMathAcousticsExample", targets: ["RiceMathAcousticsExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathAcoustics", path: "Sources/CRiceMathAcoustics"),
        .target(name: "RiceMathAcoustics", dependencies: ["CRiceMathAcoustics"]),
        .executableTarget(name: "RiceMathAcousticsExample", dependencies: ["RiceMathAcoustics"]),
        .testTarget(
            name: "RiceMathAcousticsTests",
            dependencies: ["RiceMathAcoustics"],
            path: "tests/RiceMathAcousticsTests"
        ),
    ],
    swiftLanguageModes: [.v6]
)
