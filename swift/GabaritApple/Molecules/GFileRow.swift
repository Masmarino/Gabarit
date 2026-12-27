#if canImport(SwiftUI)
import SwiftUI

public struct GFileRow: View {
    let name: String
    let detail: String
    let symbol: String
    let glyph: Font
    let ink: Color
    let ground: Color
    let side: CGFloat
    let radius: CGFloat
    let nameFont: Font
    let nameLines: Int
    let detailFont: Font
    let detailInk: Color?
    let spacing: CGFloat
    let lineSpacing: CGFloat
    let wait: Color?
    let isLoading: Bool

    public init(name: String, detail: String, symbol: String, glyph: Font = .system(size: 20, weight: .medium), ink: Color, ground: Color,
                side: CGFloat = 42, radius: CGFloat = 10, nameFont: Font = GFont.callout.weight(.semibold), nameLines: Int = 2,
                detailFont: Font = GFont.caption2, detailInk: Color? = nil, spacing: CGFloat = 12, lineSpacing: CGFloat = 2, wait: Color? = nil,
                isLoading: Bool = false) {
        self.name = name
        self.detail = detail
        self.symbol = symbol
        self.glyph = glyph
        self.ink = ink
        self.ground = ground
        self.side = side
        self.radius = radius
        self.nameFont = nameFont
        self.nameLines = nameLines
        self.detailFont = detailFont
        self.detailInk = detailInk
        self.spacing = spacing
        self.lineSpacing = lineSpacing
        self.wait = wait
        self.isLoading = isLoading
    }

    public var body: some View {
        HStack(spacing: spacing) {
            ZStack {
                RoundedRectangle(cornerRadius: radius, style: .continuous).fill(ground)
                if isLoading {
                    ProgressView().tint(wait ?? ink)
                } else {
                    Image(systemName: symbol).font(glyph).foregroundStyle(ink)
                }
            }
            .frame(width: side, height: side)
            VStack(alignment: .leading, spacing: lineSpacing) {
                Text(name).font(nameFont).lineLimit(nameLines).truncationMode(.middle)
                if let detailInk {
                    Text(detail).font(detailFont).foregroundStyle(detailInk)
                } else {
                    Text(detail).font(detailFont).opacity(0.75)
                }
            }
            Spacer(minLength: 0)
        }
    }
}

public struct GAttachmentRow: View {
    let name: String
    let detail: String
    let symbol: String
    let ink: Color
    let isLoading: Bool

    public init(_ name: String, detail: String, symbol: String, ink: Color, isLoading: Bool = false) {
        self.name = name
        self.detail = detail
        self.symbol = symbol
        self.ink = ink
        self.isLoading = isLoading
    }

    public var body: some View {
        HStack(spacing: 12) {
            Image(systemName: symbol).font(GFont.title3).foregroundStyle(ink).frame(width: 36, height: 36)
                .gPlate(radius: 9)
            VStack(alignment: .leading, spacing: 2) {
                Text(name).font(GFont.callout.weight(.semibold)).foregroundStyle(.gInk).lineLimit(2).truncationMode(.middle)
                Text(detail).font(GFont.caption).foregroundStyle(.gInk2)
            }
            Spacer(minLength: 0)
            if isLoading { ProgressView() }
        }
        .padding(10)
        .background(RoundedRectangle(cornerRadius: 12, style: .continuous).strokeBorder(GColor.hairline))
        .contentShape(Rectangle())
    }
}
#endif
