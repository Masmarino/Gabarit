#if canImport(SwiftUI)
import SwiftUI

public struct GChevron: View {
    public init() {}

    public var body: some View {
        Image(systemName: "chevron.right").font(GFont.footnote.weight(.semibold))
            .foregroundStyle(GColor.textSecondary.opacity(0.7))
            .accessibilityHidden(true)
    }
}

public struct GIconTile: View {
    let symbol: String
    let color: Color
    let size: CGFloat

    public init(_ symbol: String, color: Color, size: CGFloat = 30) {
        self.symbol = symbol
        self.color = color
        self.size = size
    }

    public var body: some View {
        let shape = RoundedRectangle(cornerRadius: size * 0.28, style: .continuous)
        ZStack {
            shape.fill(LinearGradient(colors: [color.opacity(0.95), color.opacity(0.55)], startPoint: .topLeading, endPoint: .bottomTrailing))
            shape.fill(LinearGradient(colors: [.white.opacity(0.32), .clear], startPoint: .top, endPoint: .center))
            Image(systemName: symbol)
                // Three people are wider than any other symbol.
                .font(.system(size: size * (symbol.hasPrefix("person.3") ? 0.36 : 0.5), weight: .semibold))
                .foregroundStyle(.white)
                .shadow(color: .black.opacity(0.25), radius: 1, y: 0.5)
        }
        .frame(width: size, height: size)
        .overlay(shape.strokeBorder(LinearGradient.gGlassEdge(0.45), lineWidth: 0.6))
        .shadow(color: .black.opacity(0.3), radius: 1.5, y: 1)
    }
}
#endif
