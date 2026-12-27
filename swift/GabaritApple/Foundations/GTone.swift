#if canImport(SwiftUI)
import SwiftUI

public extension GTone {
    var base: Color {
        switch self {
        case .success: GColor.success
        case .warning: GColor.warning
        case .error: GColor.error
        case .info: GColor.info
        }
    }

    var tint: Color { base.opacity(0.14) }

    var fill: Color {
        switch self {
        case .error: GTone.errorFill
        default: base
        }
    }

    private static let errorFill = Color(GColorPair(light: GPaletteValues.red700, dark: GPaletteValues.red400))

    var text: Color {
        switch self {
        case .success: GColor.successText
        case .warning: GColor.warningText
        case .error: GColor.errorText
        case .info: GColor.infoText
        }
    }

    var tintText: Color {
        switch self {
        case .success: GColor.successOnTint
        case .warning: GColor.warningOnTint
        case .error: GColor.errorOnTint
        case .info: GColor.infoOnTint
        }
    }
}
#endif
