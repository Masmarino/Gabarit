#if canImport(SwiftUI)
import SwiftUI

/// The outline of every control: a pill's corners.
public struct GControlShape: InsettableShape {
    private var amount: CGFloat = 0

    public init() {}

    public func path(in rect: CGRect) -> Path {
        RoundedRectangle(cornerRadius: GRadius.pill, style: .continuous).path(in: rect.insetBy(dx: amount, dy: amount))
    }

    public func inset(by amount: CGFloat) -> GControlShape {
        var shape = self
        shape.amount += amount
        return shape
    }
}

struct GFlatSurface<S: Shape>: View {
    let shape: S
    let density: GGlassDensity
    @Environment(\.gResolvedGround) private var ground
    @Environment(\.colorSchemeContrast) private var contrast

    var body: some View {
        let tone = GGroundToneCache.tone(of: ground)
        let ink = Color(tone.ink)
        ZStack {
            if density == .regular {
                shape.fill(Color(ground.cardFill))
            } else if ground.kind == .tinted {
                shape.fill(Color(ground.tintedSurface(tone: tone)))
            } else {
                if density == .thick { shape.fill(Color(ground.flatBase(tone: tone))) }
                shape.fill(ink.opacity(GFlatValues.trace(density)))
            }
            shape.stroke(contrast == .increased ? GColor.border : ink.opacity(GGlassValues.flatLine), lineWidth: 1)
        }
        .allowsHitTesting(false)
        .accessibilityHidden(true)
    }
}
#endif
