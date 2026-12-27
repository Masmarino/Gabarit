#if canImport(SwiftUI)
import SwiftUI

extension View {
    func gRaised<S: InsettableShape>(_ shape: S, hovering: Bool = false, pressed: Bool = false) -> some View {
        modifier(GRaised(shape: shape, hovering: hovering, pressed: pressed))
    }

    func gGlow(radius: CGFloat = 5, active: Bool = true) -> some View {
        modifier(GGlow(radius: radius, active: active))
    }

    func gBubbleRim<S: InsettableShape>(_ shape: S) -> some View {
        overlay { GBubbleRim(shape: shape) }
    }
}

public extension View {
    func gPressScale(_ pressed: Bool, to scale: CGFloat = 0.97) -> some View { modifier(GPressScale(pressed: pressed, scale: scale)) }
}

private struct GPressScale: ViewModifier {
    let pressed: Bool
    let scale: CGFloat
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    func body(content: Content) -> some View {
        content.scaleEffect(pressed && !reduceMotion ? scale : 1)
    }
}

extension ShapeStyle where Self == Color {
    func gHollow(_ strength: Double = 0.12) -> some ShapeStyle {
        shadow(.inner(color: .black.opacity(strength), radius: 1.5, y: 1))
    }
}

public extension View {
    /// A card's surface: the ground's glass, or an opaque fill with its relief.
    @ViewBuilder func gCardDepth<S: InsettableShape>(_ shape: S, fill: Color? = nil) -> some View {
        if let fill {
            environment(\.gOnSurface, true)
                .background { shape.fill(fill).shadow(color: GColor.cardShadow, radius: GShadowValues.card.radius, x: GShadowValues.card.x, y: GShadowValues.card.y) }
                .overlay {
                    shape.inset(by: 1).strokeBorder(LinearGradient(stops: [.init(color: GColor.reliefHighlight, location: 0), .init(color: .clear, location: 0.2),
                                                                           .init(color: .clear, location: 0.85), .init(color: GColor.reliefShade, location: 1)],
                                                                   startPoint: .top, endPoint: .bottom), lineWidth: 1)
                        .allowsHitTesting(false)
                        .accessibilityHidden(true)
                }
        } else {
            gGlass(.regular, in: shape)
        }
    }
}

struct GKnob: View {
    var body: some View {
        Circle().fill(LinearGradient(colors: [.white, Color(white: 0.93)], startPoint: .top, endPoint: .bottom))
    }
}

private struct GRaised<S: InsettableShape>: ViewModifier {
    let shape: S
    let hovering: Bool
    let pressed: Bool
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    func body(content: Content) -> some View {
        let lit = !pressed
        let raised = GShadowValues.raised
        content
            .overlay {
                if lit {
                    shape.fill(LinearGradient(colors: [.white.opacity(hovering ? 0.12 : 0.07), .clear, .black.opacity(0.04)], startPoint: .top, endPoint: .bottom))
                        .allowsHitTesting(false)
                        .accessibilityHidden(true)
                    shape.strokeBorder(LinearGradient(stops: [.init(color: GColor.reliefHighlight, location: 0),
                                                              .init(color: .clear, location: 0.5),
                                                              .init(color: GColor.reliefShade, location: 1)],
                                                      startPoint: .top, endPoint: .bottom), lineWidth: 1)
                        .allowsHitTesting(false)
                        .accessibilityHidden(true)
                } else {
                    shape.fill(LinearGradient(stops: [.init(color: .black.opacity(0.13), location: 0), .init(color: .clear, location: 0.45)],
                                              startPoint: .top, endPoint: .bottom))
                        .allowsHitTesting(false)
                        .accessibilityHidden(true)
                }
            }
            .compositingGroup()
            .shadow(color: lit ? GColor.reliefShadow : .clear, radius: hovering ? raised.radius + 2 : raised.radius,
                    x: raised.x, y: hovering ? raised.y + 1 : raised.y)
            .offset(y: pressed && !reduceMotion ? 0.5 : 0)
    }
}

private struct GGlow: ViewModifier {
    let radius: CGFloat
    let active: Bool
    @Environment(\.gAccentTone) private var accent

    func body(content: Content) -> some View {
        content.shadow(color: active ? GAccentStyle.color(.accent, accent).opacity(0.45) : .clear, radius: radius)
    }
}

private struct GBubbleRim<S: InsettableShape>: View {
    let shape: S
    @Environment(\.colorScheme) private var scheme

    var body: some View {
        let dark = scheme == .dark
        let top = Color.white.opacity(dark ? 0.45 : 0.4)
        let bottom = Color.white.opacity(dark ? 0.3 : 0.25)
        ZStack {
            shape.strokeBorder(Color.white.opacity(0.2), lineWidth: 0.5)
            shape.strokeBorder(LinearGradient(stops: [.init(color: top, location: 0), .init(color: .clear, location: 0.12),
                                                      .init(color: .clear, location: 0.88), .init(color: bottom, location: 1)],
                                              startPoint: .top, endPoint: .bottom), lineWidth: 1)
        }
        .allowsHitTesting(false)
        .accessibilityHidden(true)
    }
}
#endif
