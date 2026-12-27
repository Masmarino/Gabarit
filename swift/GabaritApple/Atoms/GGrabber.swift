#if canImport(SwiftUI)
import SwiftUI

public struct GGrabber: View {
    let overMedia: Bool

    public init(overMedia: Bool = false) { self.overMedia = overMedia }

    public var body: some View {
        if overMedia {
            GControlShape().fill(.white.opacity(0.35)).frame(width: 38, height: 5)
        } else {
            Capsule().fill(.gInk3).frame(width: 36, height: 4)
        }
    }
}

public struct GDropDisc: View {
    let symbol: String
    let isNear: Bool
    let tint: Color

    public init(_ symbol: String = "xmark", isNear: Bool, tint: Color = GColor.accent) {
        self.symbol = symbol
        self.isNear = isNear
        self.tint = tint
    }

    public var body: some View {
        Image(systemName: symbol)
            .font(.system(size: isNear ? 24 : 19, weight: .semibold))
            .foregroundStyle(isNear ? tint : GColor.textPrimary)
            .frame(width: isNear ? 80 : 60, height: isNear ? 80 : 60)
            .gLiquidGlass(in: Circle(), interactive: false, keepGlass: true)
            .overlay { if isNear { Circle().fill(tint.opacity(0.18)) } }
            .accessibilityHidden(true)
    }
}

public extension View {
    func gDropZone(_ isTargeted: Bool) -> some View {
        overlay {
            if isTargeted {
                RoundedRectangle(cornerRadius: GRadius.glass, style: .continuous)
                    .strokeBorder(GColor.accentText, style: StrokeStyle(lineWidth: 2, dash: [8, 6]))
                    .padding(8)
                    .allowsHitTesting(false)
            }
        }
    }
}
#endif
