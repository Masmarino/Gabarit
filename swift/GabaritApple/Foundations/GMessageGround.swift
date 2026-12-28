#if canImport(SwiftUI)
import SwiftUI

public extension View {
    internal func gOwnGround<S: InsettableShape>(_ shape: S, color: Color, opacity: Double = 1) -> some View {
        background(color.opacity(opacity), in: shape).gBubbleRim(shape)
    }

    @ViewBuilder func gMessageGround<S: InsettableShape>(own: Color?, tint: Color? = nil, opacity: Double = 1, in shape: S) -> some View {
        if let own {
            gOwnGround(shape, color: own, opacity: opacity)
        } else {
            modifier(GOthersGround(shape: shape, tint: tint)).gBubbleRim(shape)
        }
    }
}

private struct GOthersGround<S: InsettableShape>: ViewModifier {
    let shape: S
    let tint: Color?
    @Environment(\.gNestedLight) private var nested
    @Environment(\.colorScheme) private var scheme

    /// On a card, almost white on a light ground: a trace of ink sets the bubble apart.
    private var trace: Double { scheme == .light ? 0.06 : 0 }

    func body(content: Content) -> some View {
        if nested {
            content.background {
                ZStack {
                    shape.fill(GColor.glassThick)
                    shape.fill(GColor.ink.opacity(trace))
                    shape.fill(tint?.opacity(0.12) ?? .clear)
                }
            }
        } else {
            content.gSurface(shape, tint: tint)
        }
    }
}

public extension UnevenRoundedRectangle {
    static func gBubble(own: Bool, radius: CGFloat = GRadius.glass, tight: CGFloat = GRadius.xs, tightTop: Bool = false,
                        tightBottom: Bool = true) -> UnevenRoundedRectangle {
        UnevenRoundedRectangle(topLeadingRadius: !own && tightTop ? tight : radius,
                               bottomLeadingRadius: !own && tightBottom ? tight : radius,
                               bottomTrailingRadius: own && tightBottom ? tight : radius,
                               topTrailingRadius: own && tightTop ? tight : radius, style: .continuous)
    }
}
#endif
