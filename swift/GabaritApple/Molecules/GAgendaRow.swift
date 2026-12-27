#if canImport(SwiftUI)
import SwiftUI

public struct GAgendaRow: View {
    let title: String
    let detail: String?
    let start: String
    let end: String?
    let color: Color

    public init(_ title: String, detail: String? = nil, start: String, end: String? = nil, color: Color) {
        self.title = title
        self.detail = detail
        self.start = start
        self.end = end
        self.color = color
    }

    public var body: some View {
        HStack(spacing: 12) {
            VStack(alignment: .trailing, spacing: 2) {
                if let end {
                    Text(start).font(GFont.callout.weight(.semibold)).foregroundStyle(.gInk)
                    Text(end).font(GFont.caption).foregroundStyle(.gInk2)
                } else {
                    Text(start).font(GFont.caption.weight(.medium)).foregroundStyle(.gInk2)
                }
            }
            .monospacedDigit()
            .frame(width: 58, alignment: .trailing)
            GColorBar(color, width: 4)
            VStack(alignment: .leading, spacing: 2) {
                Text(title).font(GFont.body.weight(.semibold)).foregroundStyle(.gInk).lineLimit(2)
                if let detail {
                    Text(detail).font(GFont.caption).foregroundStyle(.gInk2).lineLimit(1)
                }
            }
            Spacer(minLength: 0)
        }
        .fixedSize(horizontal: false, vertical: true)
        .padding(.vertical, 10).padding(.horizontal, 12)
        .contentShape(Rectangle())
        .accessibilityElement(children: .combine)
    }
}

public struct GDayNumber: View {
    let number: String
    let font: Font
    let ink: AnyShapeStyle
    let size: CGFloat
    let ground: AnyShapeStyle?

    public init(_ number: String, font: Font, ink: some ShapeStyle, size: CGFloat, ground: AnyShapeStyle? = nil) {
        self.number = number
        self.font = font
        self.ink = AnyShapeStyle(ink)
        self.size = size
        self.ground = ground
    }

    public var body: some View {
        Text(number)
            .font(font)
            .foregroundStyle(ink)
            .frame(width: size, height: size)
            .background { if let ground { Circle().fill(ground) } }
    }
}

public struct GEventChip: View {
    let title: String
    let color: Color

    public init(_ title: String, color: Color) {
        self.title = title
        self.color = color
    }

    public var body: some View {
        HStack(spacing: 4) {
            GColorBar(color, height: 12)
            Text(title).font(GFont.caption2.weight(.medium)).foregroundStyle(.gInk).lineLimit(1).fixedSize()
                .frame(minWidth: 0, maxWidth: .infinity, alignment: .leading)
                .clipped()
        }
        .padding(.horizontal, 3).frame(height: 18)
        .gPlate(color.opacity(0.14), radius: 5)
    }
}

public struct GEventBand: View {
    let title: String
    let color: Color

    public init(_ title: String, color: Color) {
        self.title = title
        self.color = color
    }

    public var body: some View {
        Text(title).font(GFont.caption2.weight(.semibold)).foregroundStyle(.white).lineLimit(1)
            .padding(.horizontal, 6).frame(maxWidth: .infinity, alignment: .leading).frame(height: 20)
            .gPlate(color, radius: 6)
    }
}

public extension View {
    func gEventBlock(_ color: Color) -> some View {
        background(color.opacity(0.2))
            .overlay(alignment: .leading) { GColorBar(color).padding(.vertical, 3).padding(.leading, 2) }
            .clipShape(RoundedRectangle(cornerRadius: 8, style: .continuous))
    }
}
#endif
