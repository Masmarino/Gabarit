#if canImport(SwiftUI)
import SwiftUI

// The flat style (5.0, Gabarit's default). A glass is a plain surface: the ground's glass colour at `flatSurface`
// (dense, nothing seen through it), no system glass, no light on its edge, no shadow; its edge is a hairline of the
// ink at `flatLine`. What commands and lies on a panel (a button, a chip, a field) is the ink's trace over it; the
// main button is the tint, plain. The 4.x look stays one switch away: `GStyle.flat = false`, set before the first view.

/// The look of Gabarit's surfaces.
public enum GStyle {
    /// The flat style (the default) or 4.x's glass. Set it once, when the app starts.
    nonisolated(unsafe) public static var flat = true
}

/// The shape of a control's face (a button, a chip, a field, a tab): a rounded rectangle of `GRadius.pill` in the flat
/// style, a capsule in 4.x's.
public struct GControlShape: InsettableShape {
    private var amount: CGFloat = 0

    public init() {}

    public func path(in rect: CGRect) -> Path {
        let box = rect.insetBy(dx: amount, dy: amount)
        let radius = GStyle.flat ? GRadius.pill : min(box.width, box.height) / 2
        return RoundedRectangle(cornerRadius: radius, style: .continuous).path(in: box)
    }

    public func inset(by amount: CGFloat) -> GControlShape {
        var shape = self
        shape.amount += amount
        return shape
    }
}

/// What a flat surface is laid on and how it reads.
enum GFlatKind {
    /// A panel's glass at a density.
    case panel(GGlassDensity)
    /// What floats alone (a menu, a tooltip, a sheet): as dense as a sheet.
    case floating
    /// What lies on a panel and commands (a button, a chip, a field): a trace of ink.
    case control
    /// The chosen row or tab.
    case chosen
}

/// A flat surface: its fill and its hairline.
struct GFlatSurface<S: Shape>: View {
    let shape: S
    let kind: GFlatKind
    var line = true
    @Environment(\.gResolvedGround) private var ground
    @Environment(\.colorSchemeContrast) private var contrast

    var body: some View {
        let tone = GGroundToneCache.tone(of: ground)
        let ink = Color(tone.ink)
        ZStack {
            // A panel stands off the ground by its tone: the ink laid over it (darker on a light ground, lighter on a
            // dark one); what floats alone is opaque, in the same shift.
            if tinted {
                // On a tinted ambiance everything that lies on the ground is the ground's own tone, 2 % toward the ink.
                shape.fill(Color(ground.flatBase(tone: tone).mixed(with: tone.ink, 0.02)))
            } else {
                if opaque { shape.fill(Color(ground.flatBase(tone: tone))) }
                shape.fill(ink.opacity(trace))
            }
            if line || contrast == .increased {
                shape.stroke(contrast == .increased ? GColor.border : ink.opacity(GGlassValues.flatLine), lineWidth: 1)
            }
        }
        .allowsHitTesting(false)
        .accessibilityHidden(true)
    }

    private var tinted: Bool {
        if case .chosen = kind { return false }
        return ground.kind == .tinted
    }

    private var opaque: Bool {
        switch kind {
        case .panel(.thick), .floating: true
        default: false
        }
    }

    private var trace: Double {
        switch kind {
        case .panel(.thin): 0.04
        case .panel(.regular): 0.07
        case .panel(.thick), .floating: 0.07
        case .control: 0.07
        case .chosen: 0.10
        }
    }
}

/// A round button in the flat style: the ink's trace in a circle, more when held; prominent, the tint, plain.
struct GFlatRoundButtonStyle: ButtonStyle {
    var tint: Color?
    @Environment(\.gResolvedGround) private var ground

    func makeBody(configuration: Configuration) -> some View {
        let ink = Color(GGroundToneCache.tone(of: ground).ink)
        configuration.label
            .background {
                if let tint {
                    Circle().fill(tint.opacity(configuration.isPressed ? 0.86 : 1))
                } else {
                    Circle().fill(ink.opacity(configuration.isPressed ? 0.14 : 0.07))
                    Circle().strokeBorder(ink.opacity(GGlassValues.flatLine), lineWidth: 1)
                }
            }
            .contentShape(Circle())
    }
}
#endif

extension GGroundSpec {
    /// What the flat surfaces are made from: the glass colour, except on a tinted ambiance, whose glass colour is a
    /// near-black far from the ground's own tint (a gold ground would show black patches): the average of its stops
    /// with the tone's veil laid over it, as the eye sees the ground.
    func flatBase(tone: GGroundTone) -> GRGBA {
        guard kind == .tinted, !stops.isEmpty else { return glass.opacity(1) }
        let n = Double(stops.count), v = tone.veil
        func seen(_ average: Double, _ over: Double) -> Double { average * (1 - v) + over * v }
        return GRGBA(red: seen(stops.map(\.red).reduce(0, +) / n, glass.red), green: seen(stops.map(\.green).reduce(0, +) / n, glass.green),
                     blue: seen(stops.map(\.blue).reduce(0, +) / n, glass.blue), alpha: 1)
    }
}

extension GRGBA {
    func mixed(with other: GRGBA, _ amount: Double) -> GRGBA {
        GRGBA(red: red + (other.red - red) * amount, green: green + (other.green - green) * amount, blue: blue + (other.blue - blue) * amount, alpha: 1)
    }
}
