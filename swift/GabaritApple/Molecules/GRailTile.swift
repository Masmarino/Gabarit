#if canImport(SwiftUI)
import SwiftUI

public struct GRailTile: ViewModifier {
    public static let size: CGFloat = 46
    static let currentSize: CGFloat = 54

    let isCurrent: Bool
    let size: CGFloat
    let radius: (CGFloat) -> CGFloat
    let count: Int
    let mention: String?
    let isLit: Bool
    let isLive: Bool
    let glow: Color?
    let grows: Bool

    public init(isCurrent: Bool, size: CGFloat = 46, radius: @escaping (CGFloat) -> CGFloat, count: Int = 0, mention: String? = nil, isLit: Bool = true,
                isLive: Bool = false, glow: Color? = nil, grows: Bool = true) {
        self.isCurrent = isCurrent
        self.size = size
        self.radius = radius
        self.count = count
        self.mention = mention
        self.isLit = isLit
        self.isLive = isLive
        self.glow = glow
        self.grows = grows
    }

    private var small: Bool { size < Self.size }
    private var shown: CGFloat { isCurrent && grows && !small ? Self.currentSize : size }

    public func body(content: Content) -> some View {
        let shape = RoundedRectangle(cornerRadius: radius(shown), style: .continuous)
        content
            .frame(width: shown, height: shown)
            .clipShape(shape)
            .saturation(isCurrent || isLit ? 1 : 0.55)
            .opacity(isCurrent || isLit ? 1 : 0.6)
            .overlay {
                if isCurrent {
                    shape.strokeBorder(Color.white.opacity(0.95), lineWidth: 2)
                        .transition(.opacity)
                }
            }
            .shadow(color: isCurrent ? (glow ?? .white).opacity(0.75) : .black.opacity(isLit ? 0.18 : 0.08),
                    radius: isCurrent ? 14 : 5, y: isCurrent ? 0 : 2)
            .overlay(alignment: .topTrailing) {
                if count > 0 {
                    GUnreadBadge(count)
                        .shadow(color: .black.opacity(0.25), radius: 2, y: 1)
                        .offset(x: 4, y: -5)
                } else if let mention {
                    GMentionBadge(size: small ? 15 : 18, description: mention).offset(x: 3, y: -4)
                }
            }
            .overlay(alignment: .bottom) {
                if isLive { GVoiceMark(small: small).offset(y: small ? 5 : 6) }
            }
            .animation(.spring(response: 0.32, dampingFraction: 0.8), value: isCurrent)
            .contentShape(Rectangle())
    }
}

public struct GFolderPreview<Item: Hashable, Icon: View>: View {
    let items: [Item]
    let color: Color
    let size: CGFloat
    let radius: CGFloat
    let icon: (Item, CGFloat, CGFloat) -> Icon

    public init(_ items: [Item], color: Color, size: CGFloat, radius: CGFloat, @ViewBuilder icon: @escaping (Item, CGFloat, CGFloat) -> Icon) {
        self.items = items
        self.color = color
        self.size = size
        self.radius = radius
        self.icon = icon
    }

    public var body: some View {
        let gap = (size * 4 / 46).rounded()
        let mini = ((size - 2 * (size * 5 / 46).rounded() - gap) / 2).rounded(.down)
        LazyVGrid(columns: [GridItem(.fixed(mini), spacing: gap), GridItem(.fixed(mini), spacing: gap)], spacing: gap) {
            ForEach(Array(items.prefix(4)), id: \.self) { icon($0, mini, mini * radius / size) }
        }
        .frame(width: size, height: size)
        .background(color.opacity(0.3))
        .clipShape(RoundedRectangle(cornerRadius: radius, style: .continuous))
        .accessibilityHidden(true)
    }
}

public struct GRailSpace: View {
    let symbol: String
    let size: CGFloat
    let radius: CGFloat
    let isCurrent: Bool
    let count: Int

    public init(_ symbol: String, size: CGFloat, radius: CGFloat, isCurrent: Bool, count: Int = 0) {
        self.symbol = symbol
        self.size = size
        self.radius = radius
        self.isCurrent = isCurrent
        self.count = count
    }

    public var body: some View {
        let shape = RoundedRectangle(cornerRadius: radius, style: .continuous)
        Image(systemName: symbol).font(.system(size: 17, weight: .semibold)).foregroundStyle(.gInk)
            .frame(width: size, height: size)
            .contentShape(shape)
            .gLiquidGlass(in: shape)
            .overlay { if isCurrent { shape.strokeBorder(Color.white.opacity(0.95), lineWidth: 2) } }
            .overlay(alignment: .topTrailing) { if count > 0 { GUnreadBadge(count).offset(x: 4, y: -5) } }
            .animation(.spring(response: 0.32, dampingFraction: 0.8), value: isCurrent)
    }
}

public struct GDropFrame: View {
    let radius: CGFloat

    public init(radius: CGFloat = GRadius.lg) { self.radius = radius }

    public var body: some View {
        RoundedRectangle(cornerRadius: radius, style: .continuous).strokeBorder(GColor.accent, lineWidth: 2.5)
    }
}

public extension View {
    func gRailFolder(isOpen: Bool, color: Color, radius: CGFloat, closedRadius: CGFloat, inset: CGFloat) -> some View {
        let shape = RoundedRectangle(cornerRadius: isOpen ? radius : closedRadius, style: .continuous)
        return padding(isOpen ? inset : 0)
            .background {
                shape.fill(color.opacity(0.18))
                    .gLiquidGlass(in: shape, interactive: false)
                    .opacity(isOpen ? 1 : 0)
            }
    }
}
#endif
