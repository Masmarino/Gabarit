#if canImport(SwiftUI)
import SwiftUI

extension EnvironmentValues {
    var gNestedLight: Bool { (gOnSurface || gFormCardRow) && gResolvedGround.mode == .light }
}

private enum GNestedValues {
    static let floatBottom = 0.2
    static let floatSides = 0.08
    static let floatSidesBlur: CGFloat = 3
    static let floatSidesY: CGFloat = 2
    static let cardBottom = 0.12
}

private struct GOutside<S: Shape>: ViewModifier {
    let shape: S

    func body(content: Content) -> some View {
        content.mask {
            ZStack {
                Rectangle().padding(-40)
                shape.blendMode(.destinationOut)
            }
            .compositingGroup()
        }
    }
}

/// The edges of a floating control that stands on a light surface.
struct GNestedFloat<S: Shape>: ViewModifier {
    let shape: S
    var active = true
    @Environment(\.gNestedLight) private var nested
    @Environment(\.gGroundTone) private var tone
    @Environment(\.gResolvedGround) private var ground

    func body(content: Content) -> some View {
        let on = active && nested
        let ink = Color(tone.ink)
        content
            .background {
                if on {
                    ZStack {
                        shape.fill(Color(tone.shade).opacity(ground.kind.values.shadowNear)).offset(y: 1).blur(radius: 1.5)
                        shape.stroke(ink.opacity(GNestedValues.floatSides), lineWidth: 1.5)
                            .offset(y: GNestedValues.floatSidesY).blur(radius: GNestedValues.floatSidesBlur / 2)
                    }
                    .modifier(GOutside(shape: shape))
                    .allowsHitTesting(false)
                    .accessibilityHidden(true)
                }
            }
            .overlay {
                if on {
                    shape.stroke(LinearGradient(stops: [.init(color: ink.opacity(0), location: 0.55),
                                                        .init(color: ink.opacity(GNestedValues.floatBottom), location: 1)],
                                                startPoint: .top, endPoint: .bottom), lineWidth: 2)
                        .clipShape(shape)
                        .allowsHitTesting(false)
                        .accessibilityHidden(true)
                }
            }
    }
}

/// The edges of a card laid on another light surface.
struct GNestedCard<S: InsettableShape>: ViewModifier {
    let shape: S
    @Environment(\.gOnSurface) private var onSurface
    @Environment(\.gGroundTone) private var tone
    @Environment(\.gResolvedGround) private var ground

    func body(content: Content) -> some View {
        let active = onSurface && ground.mode == .light
        content
            .background {
                if active {
                    shape.fill(Color(tone.shade).opacity(ground.kind.values.shadowNear)).offset(y: 1).blur(radius: 1)
                        .modifier(GOutside(shape: shape))
                        .allowsHitTesting(false)
                        .accessibilityHidden(true)
                }
            }
            .overlay {
                if active {
                    shape.strokeBorder(LinearGradient(stops: [.init(color: Color(tone.ink).opacity(0), location: 0.75),
                                                              .init(color: Color(tone.ink).opacity(GNestedValues.cardBottom), location: 1)],
                                                      startPoint: .top, endPoint: .bottom), lineWidth: 1)
                        .allowsHitTesting(false)
                        .accessibilityHidden(true)
                }
            }
    }
}
#endif
