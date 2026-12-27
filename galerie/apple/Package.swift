// swift-tools-version: 6.4
import PackageDescription

let package = Package(
    name: "GabaritGallery",
    platforms: [.macOS(.v26)],
    dependencies: [.package(name: "Gabarit", path: "../..")],
    targets: [
        .executableTarget(name: "GabaritGallery", dependencies: [.product(name: "GabaritApple", package: "Gabarit")]),
    ]
)
