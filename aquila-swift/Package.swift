// swift-tools-version: 5.9
import PackageDescription

let package = Package(
    name: "Aquila",
    platforms: [
        .macOS(.v13),
    ],
    products: [
        .library(name: "Aquila", targets: ["Aquila"]),
        .executable(name: "AquilaDemo", targets: ["AquilaDemo"]),
    ],
    targets: [
        .target(
            name: "CAquila",
            dependencies: [],
            path: "Sources/CAquila"
        ),
        .target(
            name: "Aquila",
            dependencies: ["CAquila"],
            path: "Sources/Aquila",
            linkerSettings: [
                .linkedLibrary("aquila_core"),
                .unsafeFlags(["-L../../aquila-core/target/release"])
            ]
        ),
        .executableTarget(
            name: "AquilaDemo",
            dependencies: ["Aquila"],
            path: "Sources/AquilaDemo"
        )
    ]
)
