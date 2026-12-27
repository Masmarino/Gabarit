#if canImport(SwiftUI)
import SwiftUI

/// How an app paints its pages: Gabarit's ground, or its own.
public struct GPagePaint: Sendable {
    let paint: @MainActor @Sendable (AnyView, _ edges: Bool) -> AnyView

    public init(paint: @escaping @MainActor @Sendable (AnyView, _ edges: Bool) -> AnyView) {
        self.paint = paint
    }

    public static let ground = GPagePaint { view, edges in
        AnyView(view.modifier(GPageOnGround(edges: edges)))
    }
}

private struct GPageOnGround: ViewModifier {
    let edges: Bool
    @Environment(\.gGroundPainted) private var painted

    func body(content: Content) -> some View {
        if painted {
            content
        } else {
            content.background { GGround().ignoresSafeArea(edges: edges ? .all : []) }
        }
    }
}

public extension EnvironmentValues {
    @Entry var gPagePaint = GPagePaint.ground
    @Entry var gGroundPainted = false
}

public extension View {
    func gPageGround(edges: Bool = true) -> some View {
        modifier(GPageGround(edges: edges))
    }
}

private struct GPageGround: ViewModifier {
    let edges: Bool
    @Environment(\.gPagePaint) private var paint

    func body(content: Content) -> some View {
        paint.paint(AnyView(content), edges)
    }
}
#endif
