#if canImport(SwiftUI)
import SwiftUI

// A menu's rows (5.2; settings, a community's settings, their pages): the same everywhere, in a `GForm`'s `Section`,
// which gives the card, the height and the margins.

/// A row that opens a page: its coloured tile, its name, its value, the chevron.
public struct GMenuRow<Icon: View, Value: View>: View {
    let title: String
    let icon: Icon
    let value: Value

    public init(_ title: String, @ViewBuilder icon: () -> Icon, @ViewBuilder value: () -> Value) {
        self.title = title
        self.icon = icon()
        self.value = value()
    }

    public var body: some View {
        HStack(spacing: 12) {
            icon.accessibilityHidden(true)
            HStack(spacing: 0) {
                Text(title).font(GFont.body).foregroundStyle(.gInk).lineLimit(1).layoutPriority(1)
                Spacer(minLength: 10)
                // A slightly long value shrinks before it is cut.
                value.font(GFont.body).foregroundStyle(.gInk2).lineLimit(1).minimumScaleFactor(0.75)
            }
            GChevron()
        }
        .contentShape(Rectangle())
    }
}

public extension GMenuRow where Icon == GIconTile {
    init(_ title: String, symbol: String, color: Color, @ViewBuilder value: () -> Value = { EmptyView() }) {
        self.init(title, icon: { GIconTile(symbol, color: color) }, value: value)
    }
}

/// The chevron of a row that opens a page.
public struct GChevron: View {
    public init() {}

    public var body: some View {
        Image(systemName: "chevron.right").font(GFont.footnote.weight(.semibold))
            .foregroundStyle(GColor.textSecondary.opacity(0.7))
            .accessibilityHidden(true)
    }
}

/// A tinted tile and its symbol, in white: the icon of every menu row.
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
                // The group of three is far wider than tall: smaller, it keeps a margin in its tile.
                .font(.system(size: size * (symbol.hasPrefix("person.3") ? 0.36 : 0.5), weight: .semibold))
                .foregroundStyle(.white)
                .shadow(color: .black.opacity(0.25), radius: 1, y: 0.5)
        }
        .frame(width: size, height: size)
        .overlay(shape.strokeBorder(LinearGradient.gGlassEdge(0.45), lineWidth: 0.6))
        .shadow(color: .black.opacity(0.3), radius: 1.5, y: 1)
    }
}

public extension LinearGradient {
    /// The edge of a content glass drawn by hand: the light at the top, out in the middle, softer again at the bottom
    /// (never a slanted glint). `top`: the white's opacity at the top; the bottom takes a third of it.
    static func gGlassEdge(_ top: Double) -> LinearGradient {
        LinearGradient(stops: [.init(color: .white.opacity(top), location: 0),
                               .init(color: .white.opacity(0), location: 0.22),
                               .init(color: .white.opacity(0), location: 0.78),
                               .init(color: .white.opacity(top / 3), location: 1)],
                       startPoint: .top, endPoint: .bottom)
    }
}

public extension View {
    /// The rim of a bubble, on whatever ground it has: a line all round, and a light on its top and bottom edges.
    func gBubbleRim<S: InsettableShape>(_ shape: S) -> some View {
        overlay { GBubbleRim(shape: shape) }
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
