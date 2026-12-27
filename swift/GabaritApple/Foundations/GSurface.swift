#if canImport(SwiftUI)
import SwiftUI

public extension View {
    func gSurface<S: InsettableShape>(_ shape: S, tint: Color? = nil) -> some View {
        background(tint?.opacity(0.12) ?? .clear, in: shape)
            .gCardDepth(shape)
    }

    /// A card of content, bare inside a glass block.
    func gContentCard() -> some View { modifier(GContentCard()) }

    func gGlassBlock() -> some View {
        environment(\.gInGlass, true).gGlass(.regular)
    }
}

public extension EnvironmentValues {
    @Entry var gInGlass = false
}

private struct GContentCard: ViewModifier {
    @Environment(\.gInGlass) private var inGlass

    func body(content: Content) -> some View {
        if inGlass { content } else { content.gSurface(RoundedRectangle(cornerRadius: GRadius.glass, style: .continuous)) }
    }
}
#endif
