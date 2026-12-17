#if canImport(SwiftUI)
import SwiftUI

// The two glasses (4.0). The content glass (`gGlass`) for panels, cards, lists, forms: dense enough that a long text
// reads, the light on its top edge and a half-point rim, a wide soft shadow, 22 points of radius. The liquid glass
// (`gLiquidGlass`, `GGlassGroup`, `.buttonStyle(.glass)`) for what commands and floats: a tab bar, a search, a round
// button, a menu. Never the liquid glass for content (bubbles, lists, forms).
// "Reduce transparency": the content glass becomes a dense colour (`GGlassValues.reduced`). "Increase contrast": its
// light becomes a true rim (`GColor.border`).

/// The content glass's density: thin (behind a little text), regular (a panel), thick (a sheet, a long text, the
/// chosen row).
public enum GGlassDensity: Sendable, Hashable, CaseIterable {
    case thin, regular, thick

    /// Its colour's opacity on a ground of this kind.
    public func opacity(_ kind: GGlassKind) -> Double {
        switch self {
        case .thin: kind.values.thin
        case .regular: kind.values.regular
        case .thick: kind.values.thick
        }
    }
}

public extension GGroundSpec {
    /// The content glass's colour at a density.
    func glassColor(_ density: GGlassDensity) -> Color { Color(glass.opacity(density.opacity(kind))) }
}

public extension View {
    /// The content glass behind this view, in `shape` (by default a rounded rectangle of `GRadius.glass`).
    func gGlass(_ density: GGlassDensity = .regular) -> some View {
        modifier(GGlass(density: density, shape: RoundedRectangle(cornerRadius: GRadius.glass, style: .continuous)))
    }

    /// The content glass behind this view, in a shape of one's own.
    func gGlass<S: InsettableShape>(_ density: GGlassDensity = .regular, in shape: S) -> some View {
        modifier(GGlass(density: density, shape: shape))
    }
}

/// The content glass: the system's glass tinted with the ground's glass colour at the density, its light (a point on
/// the top edge, a half-point rim), its two shadows. A dense colour when the system asks for less transparency.
public struct GGlass<S: InsettableShape>: ViewModifier {
    let density: GGlassDensity
    let shape: S
    @Environment(\.gGround) private var ground
    @Environment(\.colorScheme) private var scheme
    @Environment(\.accessibilityReduceTransparency) private var reduceTransparency

    public init(density: GGlassDensity, shape: S) {
        self.density = density
        self.shape = shape
    }

    public func body(content: Content) -> some View {
        let spec = ground ?? (scheme == .dark ? GGroundValues.dark : GGroundValues.light)
        let tone = GGroundToneCache.tone(of: spec)
        let kind = spec.kind.values
        if GStyle.flat {
            // 5.0: a plain surface and its hairline; nothing seen through it, no light, no shadow.
            content
                .environment(\.gOnSurface, true)
                .contentShape(shape)
                .background { GFlatSurface(shape: shape, kind: .panel(density)) }
        } else {
        content
            // What is in it is laid in a surface (4.1.1): on a light ground, its hollows and chips take an edge of ink.
            .environment(\.gOnSurface, true)
            .background {
                if reduceTransparency {
                    shape.fill(Color(spec.glass.opacity(GGlassValues.reduced)))
                } else {
                    shape.fill(Color.clear)
                        .glassEffect(.clear.tint(spec.glassColor(density)), in: shape)
                }
            }
            .background {
                GGlassShadow(shape: shape, color: Color(tone.shade), far: kind.shadow, near: kind.shadowNear)
            }
            .overlay { GGlassRim(shape: shape, rim: kind.rim, edge: kind.rimEdge) }
        }
    }
}

// MARK: In a surface

public extension EnvironmentValues {
    /// This view is laid in a surface of content glass (4.1.1): a card (`gGlass`, `gCardDepth`, `gSurface`), a sheet
    /// (`gSheetGround`), thick glass. On a light ground, white glass vanishes there; what is in it keeps its ground and
    /// takes a glass's edge: what floats (a chip, a glass button, a choice's face) its light at the top and its shade at
    /// the bottom, a hollow (a field) the other way round, a form's section a sharper shadow and a fine edge at the bottom.
    /// On a light ground the dark half does the work.
    @Entry var gOnSurface = false
}

extension EnvironmentValues {
    /// A control laid in a light surface: in a surface of content glass, or in a form's card, on a light ground.
    var gNestedLight: Bool { (gOnSurface || gFormCardRow) && gResolvedGround.mode == .light }
}

/// The glass's edges in a light surface (4.1.1), in the ground's ink.
enum GNestedEdgeValues {
    /// What floats: the fine edge at its bottom.
    static let floatBottom = 0.2
    /// What floats: the soft pass along its sides, blurred and moved down.
    static let floatSides = 0.08
    static let floatSidesBlur: CGFloat = 3
    static let floatSidesY: CGFloat = 2
    /// A hollow: the shadow under its top edge, and the trace all round.
    static let hollowShadow = 0.14
    static let hollowTrace = 0.06
    /// A form's section: the fine edge at its bottom.
    static let cardBottom = 0.12
}

/// Outside `shape` only: a translucent glass would show what is drawn under it through itself.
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

/// The edge of what floats in a light surface (4.1.1): a chip, a glass button, a choice's face. The system's glass keeps
/// its light at the top; this lays its shade at the bottom: a fine edge of ink, a soft pass along the sides that follows
/// the curve, a tight contact shadow under it. Out of a light surface, or `active` false: nothing.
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
                        // The contact shadow, tight under it.
                        shape.fill(Color(tone.shade).opacity(ground.kind.values.shadowNear)).offset(y: 1).blur(radius: 1.5)
                        // The soft pass along its sides, moved down: it follows the curve, not the top.
                        shape.stroke(ink.opacity(GNestedEdgeValues.floatSides), lineWidth: 1.5)
                            .offset(y: GNestedEdgeValues.floatSidesY).blur(radius: GNestedEdgeValues.floatSidesBlur / 2)
                    }
                    .modifier(GOutside(shape: shape))
                    .allowsHitTesting(false)
                    .accessibilityHidden(true)
                }
            }
            .overlay {
                if on {
                    // The fine edge at the bottom: a point inside the shape, the ink coming in from its lower half.
                    shape.stroke(LinearGradient(stops: [.init(color: ink.opacity(0), location: 0.55),
                                                        .init(color: ink.opacity(GNestedEdgeValues.floatBottom), location: 1)],
                                                startPoint: .top, endPoint: .bottom), lineWidth: 2)
                        .clipShape(shape)
                        .allowsHitTesting(false)
                        .accessibilityHidden(true)
                }
            }
    }
}

/// A form's section in a light surface (4.1.1): its card as on the ground, a sharper near shadow, a fine edge of ink at
/// its bottom only. `active` false: nothing.
struct GNestedCard<S: InsettableShape>: ViewModifier {
    let shape: S
    let active: Bool
    @Environment(\.gGroundTone) private var tone
    @Environment(\.gResolvedGround) private var ground

    func body(content: Content) -> some View {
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
                                                              .init(color: Color(tone.ink).opacity(GNestedEdgeValues.cardBottom), location: 1)],
                                                      startPoint: .top, endPoint: .bottom), lineWidth: 1)
                        .allowsHitTesting(false)
                        .accessibilityHidden(true)
                }
            }
    }
}

/// The content glass's light: a point of light on its top edge, a half-point rim all round; a true rim (`GColor.border`)
/// when the system asks for more contrast.
struct GGlassRim<S: InsettableShape>: View {
    let shape: S
    let rim: Double
    let edge: Double
    @Environment(\.colorSchemeContrast) private var contrast

    var body: some View {
        Group {
            if contrast == .increased {
                shape.strokeBorder(GColor.border, lineWidth: 1)
            } else {
                ZStack {
                    shape.strokeBorder(Color.white.opacity(edge), lineWidth: 0.5)
                    shape.strokeBorder(LinearGradient(stops: [.init(color: .white.opacity(rim), location: 0),
                                                              .init(color: .white.opacity(0), location: 0.12)],
                                                      startPoint: .top, endPoint: .bottom), lineWidth: 1)
                }
            }
        }
        .allowsHitTesting(false)
        .accessibilityHidden(true)
    }
}

/// The glass's shadows, as CSS draws a box's: a wide soft one and a near one, each moved down and shrunk by its spread,
/// and cut out under the glass (a translucent panel would show its own shadow through it).
struct GGlassShadow<S: InsettableShape>: View {
    let shape: S
    let color: Color
    let far: Double
    let near: Double
    var liquid = false

    var body: some View {
        let v = GGlassValues.self
        ZStack {
            if liquid {
                layer(opacity: far, y: v.shadowLiquidY, blur: v.shadowLiquidBlur, spread: v.shadowLiquidSpread)
            } else {
                layer(opacity: far, y: v.shadowY, blur: v.shadowBlur, spread: v.shadowSpread)
                layer(opacity: near, y: v.shadowNearY, blur: v.shadowNearBlur, spread: v.shadowNearSpread)
            }
        }
        .mask {
            // Everything but the glass itself.
            ZStack {
                Rectangle().padding(-120)
                shape.blendMode(.destinationOut)
            }
            .compositingGroup()
        }
        .allowsHitTesting(false)
        .accessibilityHidden(true)
    }

    private func layer(opacity: Double, y: Double, blur: Double, spread: Double) -> some View {
        shape.inset(by: -spread).fill(color.opacity(opacity)).offset(y: y).blur(radius: blur / 2)
    }
}

// MARK: Liquid glass

public extension View {
    /// The liquid glass (Liquid Glass): for what commands and floats (a tab bar, a search, a round button, a menu). It
    /// answers the finger and the pointer (`interactive`). In a `GGlassGroup`, neighbouring glasses melt into each other.
    /// `thin` (4.1): the system's clear glass, what is under it seen as it is (a label, a segmented control's track), so
    /// the text that holds on the ground holds on it.
    /// `keepGlass` (5.0): the system's liquid glass even in the flat style, for what the design keeps in glass (a bar's
    /// round buttons, the calls of a conversation).
    func gLiquidGlass<S: Shape>(in shape: S, interactive: Bool = true, thin: Bool = false, keepGlass: Bool = false) -> some View {
        modifier(GLiquidGlass(shape: shape, interactive: interactive, thin: thin, keepGlass: keepGlass))
    }

    /// The liquid glass in a capsule.
    func gLiquidGlass(interactive: Bool = true, thin: Bool = false) -> some View {
        modifier(GLiquidGlass(shape: GControlShape(), interactive: interactive, thin: thin))
    }
}

/// The liquid glass: the system's own, a little whiter on a dark ground (the tone's `liquid`). With less transparency,
/// the system draws it dense by itself.
public struct GLiquidGlass<S: Shape>: ViewModifier {
    let shape: S
    let interactive: Bool
    var thin: Bool
    var keepGlass = false
    @Environment(\.gGroundTone) private var tone
    @Environment(\.colorSchemeContrast) private var contrast

    public init(shape: S, interactive: Bool = true, thin: Bool = false, keepGlass: Bool = false) {
        self.keepGlass = keepGlass
        self.shape = shape
        self.interactive = interactive
        self.thin = thin
    }

    public func body(content: Content) -> some View {
        if GStyle.flat && !keepGlass {
            // 5.0: what floats is a dense surface of the ground's glass; what is thin, the ink's trace.
            // The surface does not take touches: the shape is the control's touch area (as the system glass was).
            content.contentShape(shape).background { GFlatSurface(shape: shape, kind: thin ? .control : .floating) }
        } else {
        let glass = (thin ? Glass.clear : Glass.regular.tint(Color.white.opacity(tone.liquid * 0.5))).interactive(interactive)
        content
            .glassEffect(glass, in: shape)
            .overlay {
                if contrast == .increased {
                    shape.stroke(GColor.border, lineWidth: 1).allowsHitTesting(false).accessibilityHidden(true)
                }
            }
        }
    }
}

/// Liquid glasses that sit together (a bar's buttons, a search and its button): they melt into each other when they
/// come close, and share one sampling of what is under them. `spacing`: how close is close.
public struct GGlassGroup<Content: View>: View {
    var spacing: CGFloat?
    @ViewBuilder let content: Content

    public init(spacing: CGFloat? = nil, @ViewBuilder content: () -> Content) {
        self.spacing = spacing
        self.content = content()
    }

    public var body: some View {
        GlassEffectContainer(spacing: spacing) { content }
    }
}

/// A round button of liquid glass (an icon: compose, call, close): the system's glass button, in a circle, with Gabarit's
/// ink. `prominent`: filled with the ink (the one thing to do), or with the accent of the ground's or the app's (4.2).
public struct GRoundButton: View {
    let systemImage: String
    let title: String
    var prominent: Bool
    let action: () -> Void
    @ScaledMetric(relativeTo: .body) private var size: CGFloat = 20
    @Environment(\.gAccentTone) private var accent

    public init(systemImage: String, title: String, prominent: Bool = false, action: @escaping () -> Void) {
        self.systemImage = systemImage
        self.title = title
        self.prominent = prominent
        self.action = action
    }

    public var body: some View {
        if GStyle.flat {
            Button(action: action) { prominent ? AnyView(prominentLabel.foregroundStyle(accent.map { Color($0.onAccent) } ?? GColor.onPrimary)) : AnyView(label.foregroundStyle(.gInk)) }
                .buttonStyle(GFlatRoundButtonStyle(tint: prominent ? (accent.map { Color($0.accent) } ?? GColor.primary) : nil))
                .help(title)
                .accessibilityLabel(title)
        } else if prominent {
            Button(action: action) { prominentLabel }
                .buttonStyle(.glassProminent)
                .buttonBorderShape(.circle)
                .tint(accent.map { Color($0.accent) } ?? GColor.primary)
                .help(title)
                .accessibilityLabel(title)
        } else {
            Button(action: action) { label.foregroundStyle(.gInk) }
                .buttonStyle(.glass)
                .buttonBorderShape(.circle)
                .help(title)
                .accessibilityLabel(title)
        }
    }

    /// On the accent (4.2), the ink on it; on the ink, the system's.
    @ViewBuilder private var prominentLabel: some View {
        if let accent { label.foregroundStyle(Color(accent.onAccent)) } else { label }
    }

    private var label: some View {
        Image(systemName: systemImage)
            .font(.system(size: min(size, 28) * 0.8, weight: .medium))
            .frame(width: min(size, 28), height: min(size, 28))
            .padding(4)
    }
}
#endif
