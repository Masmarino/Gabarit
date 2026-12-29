#if canImport(SwiftUI)
import SwiftUI

/// How the controls of a screen look: the system's liquid glass, or the flat shapes of the desktop.
public enum GControlFace: Sendable, Hashable {
    case glass
    case flat

    /// The photo of a conversation row.
    public var rowPhoto: CGFloat { self == .flat ? 44 : 48 }

    public func bubble(own: Bool, firstInGroup: Bool = true, lastInGroup: Bool = true) -> UnevenRoundedRectangle {
        switch self {
        case .glass: .gBubble(own: own, radius: 20, tight: 6, tightTop: !firstInGroup)
        case .flat: .gBubble(own: own, radius: 10, tight: 4, tightBottom: lastInGroup)
        }
    }
}

public extension EnvironmentValues {
    @Entry var gControlFace = GControlFace.glass
}

public extension View {
    /// The ground of a message field: it keeps its corners when the text grows.
    func gComposerField(height: CGFloat) -> some View {
        gControlGlass(in: RoundedRectangle(cornerRadius: height / 2, style: .continuous), interactive: false)
            .modifier(GFlatGround())
    }

    internal func gControlGlass<S: Shape>(in shape: S, interactive: Bool = true, prominent: GProminentTint? = nil) -> some View {
        modifier(GControlGlass(shape: shape, interactive: interactive, prominent: prominent))
    }
}

/// A control that floats over a list: flat, it lets the messages show through, so it gets an opaque ground of its own.
internal struct GFlatGround: ViewModifier {
    @Environment(\.gControlFace) private var face

    func body(content: Content) -> some View {
        content.background { if face == .flat { GControlShape().fill(GColor.surfaceOpaque) } }
    }
}

private struct GControlGlass<S: Shape>: ViewModifier {
    let shape: S
    let interactive: Bool
    let prominent: GProminentTint?
    @Environment(\.gControlFace) private var face

    func body(content: Content) -> some View {
        switch face {
        case .glass: content.gLiquidGlass(in: shape, interactive: interactive, keepGlass: true)
        case .flat: content.contentShape(GControlShape()).gLiquidControl(prominent: prominent)
        }
    }
}
#endif
