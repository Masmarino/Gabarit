#if canImport(SwiftUI)
import SwiftUI

public struct GReactionBar<Slots: View>: View {
    let slots: Slots

    public init(@ViewBuilder slots: () -> Slots) { self.slots = slots() }

    public var body: some View {
        HStack(spacing: 0) { slots }
            .padding(.horizontal, 6)
            .gCardDepth(Capsule(), fill: GColor.surfaceOpaque)
    }
}

public struct GReactionSlot<Glyph: View>: View {
    let width: CGFloat
    let isCurrent: Bool
    let glyph: Glyph

    public init(width: CGFloat, isCurrent: Bool, @ViewBuilder glyph: () -> Glyph) {
        self.width = width
        self.isCurrent = isCurrent
        self.glyph = glyph()
    }

    public var body: some View {
        glyph
            .frame(width: width, height: 44)
            .background { if isCurrent { Circle().fill(GColor.accent.opacity(0.85)).frame(width: 42, height: 42) } }
    }
}
#endif
