#if canImport(SwiftUI)
import SwiftUI

public struct GTag: View {
    let title: String
    let symbol: String?
    let symbolFont: Font?
    let font: Font
    let ink: AnyShapeStyle
    let ground: AnyShapeStyle
    let rim: Color?
    let insets: CGSize
    let height: CGFloat?
    let radius: CGFloat?
    let spacing: CGFloat?
    let tracking: CGFloat

    public init(_ title: String, symbol: String? = nil, symbolFont: Font? = nil, font: Font, ink: some ShapeStyle = Color.white,
                ground: some ShapeStyle, rim: Color? = nil, insets: CGSize = CGSize(width: 8, height: 3), height: CGFloat? = nil,
                radius: CGFloat? = nil, spacing: CGFloat? = 5, tracking: CGFloat = 0) {
        self.title = title
        self.symbol = symbol
        self.symbolFont = symbolFont
        self.font = font
        self.ink = AnyShapeStyle(ink)
        self.ground = AnyShapeStyle(ground)
        self.rim = rim
        self.insets = insets
        self.height = height
        self.radius = radius
        self.spacing = spacing
        self.tracking = tracking
    }

    public var body: some View {
        Group {
            if let symbol, spacing == nil {
                Label(title, systemImage: symbol)
            } else {
                HStack(spacing: spacing) {
                    if let symbol { Image(systemName: symbol).font(symbolFont ?? font) }
                    Text(title).tracking(tracking)
                }
            }
        }
        .font(font)
        .foregroundStyle(ink)
        .padding(.horizontal, insets.width)
        .padding(.vertical, insets.height)
        .frame(height: height)
        .background(ground, in: radius.map { AnyShape(RoundedRectangle(cornerRadius: $0, style: .continuous)) } ?? AnyShape(GControlShape()))
        .overlay {
            if let rim {
                if let radius {
                    RoundedRectangle(cornerRadius: radius, style: .continuous).strokeBorder(rim, lineWidth: 1)
                } else {
                    GControlShape().strokeBorder(rim, lineWidth: 1)
                }
            }
        }
    }
}

public struct GMediaLabel: View {
    let title: String
    let symbol: String?
    let font: Font
    let veil: Double
    let insets: CGSize
    let radius: CGFloat?
    let spacing: CGFloat?

    public init(_ title: String, symbol: String? = nil, font: Font = GFont.caption, veil: Double = 0.45,
                insets: CGSize = CGSize(width: 8, height: 4), radius: CGFloat? = nil, spacing: CGFloat? = 4) {
        self.title = title
        self.symbol = symbol
        self.font = font
        self.veil = veil
        self.insets = insets
        self.radius = radius
        self.spacing = spacing
    }

    public var body: some View {
        GTag(title, symbol: symbol, font: font, ground: Color.black.opacity(veil), insets: insets, radius: radius, spacing: spacing)
    }
}

public struct GDotChip: View {
    let title: String
    let color: Color

    public init(_ title: String, color: Color) {
        self.title = title
        self.color = color
    }

    public var body: some View {
        HStack(spacing: 5) {
            GDot(color, size: 8, rim: Color.black.opacity(0.12), rimWidth: 0.5).accessibilityHidden(true)
            Text(title).font(GFont.caption.weight(.medium)).foregroundStyle(.gInk).lineLimit(1)
        }
        .padding(.horizontal, 8).padding(.vertical, 3)
        .background(GColor.hover, in: GControlShape())
        .overlay { GControlShape().strokeBorder(GColor.hairline, lineWidth: 1) }
    }
}

public struct GRemovableChip: View {
    let title: String
    let removeTitle: String
    let onRemove: () -> Void

    public init(_ title: String, removeTitle: String, onRemove: @escaping () -> Void) {
        self.title = title
        self.removeTitle = removeTitle
        self.onRemove = onRemove
    }

    public var body: some View {
        HStack(spacing: 4) {
            Text(title).font(GFont.callout).foregroundStyle(.gInk)
            Button(action: onRemove) {
                Image(systemName: "xmark").font(.system(size: 9, weight: .bold)).foregroundStyle(.gInk2)
                    .frame(width: 16, height: 16).contentShape(Rectangle())
            }
            .buttonStyle(.plain)
            .accessibilityLabel(removeTitle)
        }
        .padding(.leading, 10).padding(.trailing, 4).padding(.vertical, 4)
        .gLiquidControl(in: GControlShape())
    }
}
#endif
