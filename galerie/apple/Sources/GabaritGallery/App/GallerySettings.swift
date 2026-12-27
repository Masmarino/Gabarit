import GabaritApple
import SwiftUI

enum GalleryAppearance: String, CaseIterable {
    case light = "Light"
    case dark = "Dark"
    case black = "Black"

    var ground: GGroundSpec {
        switch self {
        case .light: GGroundValues.light
        case .dark: GGroundValues.dark
        case .black: GGroundValues.black
        }
    }
}

@MainActor @Observable
final class GallerySettings {
    static let ownGround = "gabarit"
    static let ambiances = GGroundValues.all.filter { ambiance in !GalleryAppearance.allCases.contains { $0.ground.name == ambiance.name } }

    var appearance = GalleryAppearance.light
    var ambiance = GallerySettings.ownGround
    var largeText = false
    var selection: String

    init(arguments: GalleryArguments = GalleryArguments([])) {
        selection = arguments.value("component") ?? GalleryEntry.all[0].name
        if let name = arguments.value("appearance"), let chosen = GalleryAppearance(rawValue: name.capitalized) { appearance = chosen }
        if let name = arguments.value("ground") { ambiance = name }
    }

    /// An ambiance brings its own mode, light or dark.
    var ground: GGroundSpec { Self.ambiances.first { $0.name == ambiance } ?? appearance.ground }

    var entry: GalleryEntry? { GalleryEntry.all.first { $0.names.contains(selection) } }
}
