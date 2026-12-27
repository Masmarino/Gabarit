#if canImport(SwiftUI)
import SwiftUI

public struct GSymbolDisc: View {
    let symbol: String
    let size: CGFloat
    let font: Font
    let ink: AnyShapeStyle
    let ground: AnyShapeStyle
    let radius: CGFloat?
    let rim: Color?
    let rimWidth: CGFloat

    public init(_ symbol: String, size: CGFloat, font: Font, ink: some ShapeStyle = Color.white, ground: some ShapeStyle,
                radius: CGFloat? = nil, rim: Color? = nil, rimWidth: CGFloat = 2) {
        self.symbol = symbol
        self.size = size
        self.font = font
        self.ink = AnyShapeStyle(ink)
        self.ground = AnyShapeStyle(ground)
        self.radius = radius
        self.rim = rim
        self.rimWidth = rimWidth
    }

    public var body: some View {
        let shape = radius.map { AnyShape(RoundedRectangle(cornerRadius: $0, style: .continuous)) } ?? AnyShape(Circle())
        Image(systemName: symbol)
            .font(font)
            .foregroundStyle(ink)
            .frame(width: size, height: size)
            .background(ground, in: shape)
            .overlay {
                if let rim {
                    if let radius {
                        RoundedRectangle(cornerRadius: radius, style: .continuous).strokeBorder(rim, lineWidth: rimWidth)
                    } else {
                        Circle().strokeBorder(rim, lineWidth: rimWidth)
                    }
                }
            }
    }
}

public struct GFramedSymbol: View {
    let symbol: String
    let size: CGFloat
    let glyph: CGFloat

    public init(_ symbol: String, size: CGFloat = 72, glyph: CGFloat = 28) {
        self.symbol = symbol
        self.size = size
        self.glyph = glyph
    }

    public var body: some View {
        Image(systemName: symbol)
            .font(.system(size: glyph, weight: .semibold))
            .foregroundStyle(.gAccentText)
            .frame(width: size, height: size)
            .gSurface(Circle())
    }
}

struct GSymbolHalo: View {
    let symbol: String
    let tint: Color

    init(_ symbol: String, tint: Color = GColor.accent) {
        self.symbol = symbol
        self.tint = tint
    }

    var body: some View {
        ZStack {
            Circle().fill(tint.opacity(0.08)).frame(width: 84, height: 84)
            Circle().fill(tint.opacity(0.14)).frame(width: 60, height: 60)
            Image(systemName: symbol).font(.system(size: 24, weight: .semibold)).foregroundStyle(tint)
        }
        .accessibilityHidden(true)
    }
}

public struct GHeroSymbol: View {
    let symbol: String

    public init(_ symbol: String) { self.symbol = symbol }

    public var body: some View {
        ZStack {
            ForEach(0..<3) { ring in
                RoundedRectangle(cornerRadius: GRadius.lg + CGFloat(ring) * 8, style: .continuous)
                    .strokeBorder(GColor.hairline.opacity(1 - Double(ring) * 0.3), lineWidth: 1)
                    .frame(width: 112 + CGFloat(ring) * 36, height: 112 + CGFloat(ring) * 36)
            }
            RoundedRectangle(cornerRadius: GRadius.lg, style: .continuous)
                .fill(GColor.surface)
                .overlay {
                    RoundedRectangle(cornerRadius: GRadius.lg, style: .continuous)
                        .strokeBorder(GColor.accent.opacity(0.45), lineWidth: 1)
                }
                .frame(width: 112, height: 112)
            Image(systemName: symbol)
                .font(.system(size: 44, weight: .regular))
                .foregroundStyle(.gAccentText)
        }
        .accessibilityHidden(true)
    }
}

public struct GToolFace: View {
    let symbol: String
    let isOn: Bool

    public init(_ symbol: String, isOn: Bool = false) {
        self.symbol = symbol
        self.isOn = isOn
    }

    public var body: some View {
        Image(systemName: symbol).font(GFont.body.weight(.medium)).frame(width: 40, height: 40)
            .background(Circle().fill(GColor.accent.opacity(isOn ? 0.2 : 0)).padding(3))
            .contentShape(Rectangle())
            .animation(.snappy, value: isOn)
    }
}
#endif
