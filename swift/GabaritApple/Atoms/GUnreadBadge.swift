#if canImport(SwiftUI)
import SwiftUI

public struct GUnreadBadge: View {
    public static let font = Font.system(size: 11, weight: .bold).monospacedDigit()

    let count: Int
    let color: Color
    let ink: Color
    let size: CGFloat
    let inset: CGFloat
    let font: Font
    let capped: Bool

    public init(_ count: Int, color: Color = GColor.accent, ink: Color = .white, size: CGFloat = 18, inset: CGFloat = 5,
                font: Font = GUnreadBadge.font, capped: Bool = true) {
        self.count = count
        self.color = color
        self.ink = ink
        self.size = size
        self.inset = inset
        self.font = font
        self.capped = capped
    }

    static func text(_ count: Int) -> String { count > 99 ? "99+" : "\(count)" }

    public var body: some View {
        Text(capped ? Self.text(count) : "\(count)")
            .font(font)
            .foregroundStyle(ink)
            .padding(.horizontal, inset)
            .frame(minWidth: size, minHeight: size)
            .background(color, in: GControlShape())
    }
}

public struct GMentionBadge: View {
    let size: CGFloat
    let description: String

    public init(size: CGFloat = 22, description: String) {
        self.size = size
        self.description = description
    }

    public var body: some View {
        GSymbolDisc("at", size: size, font: .system(size: size * 0.55, weight: .heavy), ground: GColor.accent)
            .accessibilityLabel(description)
    }
}

public struct GUnreadMark: View {
    public init() {}

    public var body: some View {
        GControlShape().fill(GColor.textPrimary).frame(width: 3, height: 8).accessibilityHidden(true)
    }
}

public struct GUnreadDisc: View {
    let size: CGFloat
    let rim: Color

    public init(size: CGFloat = 16, rim: Color = GColor.background) {
        self.size = size
        self.rim = rim
    }

    public var body: some View {
        Circle().fill(GColor.accent).frame(width: size, height: size)
            .overlay(Circle().stroke(rim, lineWidth: 2.5))
    }
}
#endif
