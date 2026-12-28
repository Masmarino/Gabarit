#if canImport(SwiftUI)
import SwiftUI

public enum GSwatchMark: Sendable {
    case ring(width: CGFloat, gap: CGFloat)
    case check(glyph: CGFloat)
    case checkAndRing(glyph: CGFloat)
}

public struct GColorSwatch: View {
    let color: Color
    let title: String
    let isSelected: Bool
    let size: CGFloat
    let mark: GSwatchMark
    let action: () -> Void

    public init(_ color: Color, title: String, isSelected: Bool, size: CGFloat = 30, mark: GSwatchMark = .checkAndRing(glyph: 13),
                action: @escaping () -> Void) {
        self.color = color
        self.title = title
        self.isSelected = isSelected
        self.size = size
        self.mark = mark
        self.action = action
    }

    public var body: some View {
        Button(action: action) { face }
            .buttonStyle(.plain)
            .accessibilityLabel(title)
            .accessibilityAddTraits(isSelected ? .isSelected : [])
    }

    @ViewBuilder private var face: some View {
        let disc = Circle().fill(color).frame(width: size, height: size)
        switch mark {
        case let .ring(width, gap):
            disc.overlay { if isSelected { Circle().strokeBorder(GColor.textPrimary, lineWidth: width).padding(-gap) } }
        case let .check(glyph):
            disc.overlay { check(glyph) }
        case let .checkAndRing(glyph):
            disc.overlay { check(glyph) }
                .padding(3)
                .overlay { Circle().strokeBorder(isSelected ? color : .clear, lineWidth: 2) }
        }
    }

    @ViewBuilder private func check(_ glyph: CGFloat) -> some View {
        if isSelected { Image(systemName: "checkmark").font(.system(size: glyph, weight: .bold)).foregroundStyle(.white) }
    }
}

public struct GColorDisc: View {
    let colors: [Color]
    let symbol: String?
    let title: String
    let isSelected: Bool
    let action: () -> Void

    public init(colors: [Color] = [], symbol: String? = nil, title: String, isSelected: Bool, action: @escaping () -> Void) {
        self.colors = colors
        self.symbol = symbol
        self.title = title
        self.isSelected = isSelected
        self.action = action
    }

    public var body: some View {
        Button(action: action) {
            ZStack {
                if colors.isEmpty {
                    Circle().fill(GColor.track.opacity(0.5))
                } else {
                    Circle().fill(LinearGradient(colors: colors.count > 1 ? colors : colors + colors, startPoint: .top, endPoint: .bottom))
                }
                if let symbol { Image(systemName: symbol).font(.system(size: 17)).foregroundStyle(GColor.textDiscret) }
            }
            .aspectRatio(1, contentMode: .fit)
            .overlay { Circle().strokeBorder(isSelected ? GColor.accent : GColor.hairline, lineWidth: isSelected ? 2.5 : 1) }
        }
        .buttonStyle(.plain)
        .help(title)
        .accessibilityLabel(title)
        .accessibilityAddTraits(isSelected ? .isSelected : [])
    }
}

public struct GSelectableSwatch: View {
    let ground: AnyShapeStyle
    let outlined: Bool
    let isSelected: Bool
    let isLocked: Bool

    public init(ground: some ShapeStyle, outlined: Bool = false, isSelected: Bool, isLocked: Bool = false) {
        self.ground = AnyShapeStyle(ground)
        self.outlined = outlined
        self.isSelected = isSelected
        self.isLocked = isLocked
    }

    public var body: some View {
        let shape = RoundedRectangle(cornerRadius: 14, style: .continuous)
        shape.fill(ground)
            .frame(width: 56, height: 56)
            .overlay { if outlined { shape.strokeBorder(GColor.hairline, lineWidth: 1) } }
            .overlay {
                if isLocked { GSymbolDisc("lock.fill", size: 28, font: .system(size: 14, weight: .semibold), ground: Color.black.opacity(0.35)) }
            }
            .overlay { if isSelected { shape.inset(by: -5).strokeBorder(GColor.accent, lineWidth: 2) } }
            .overlay(alignment: .topTrailing) {
                // Centred on the corner of the ring.
                if isSelected && !isLocked {
                    GSymbolDisc("checkmark", size: 20, font: .system(size: 10, weight: .heavy), ground: GColor.accent)
                        .offset(x: 9, y: -9)
                }
            }
            .padding(5)
            .contentShape(Rectangle())
    }
}

public struct GColorChoice: View {
    let color: Color?
    let isCrossed: Bool
    let isSelected: Bool

    public init(_ color: Color?, isCrossed: Bool = false, isSelected: Bool) {
        self.color = color
        self.isCrossed = isCrossed
        self.isSelected = isSelected
    }

    public var body: some View {
        Circle()
            .fill(color ?? .clear)
            .overlay(Circle().strokeBorder(Color.secondary.opacity(0.35), lineWidth: 1))
            .overlay { if isCrossed { Image(systemName: "circle.slash").foregroundStyle(.gInk2) } }
            .padding(3)
            .overlay(Circle().strokeBorder(GColor.accent, lineWidth: isSelected ? 3 : 0))
            .frame(width: 44, height: 44)
    }
}
#endif
