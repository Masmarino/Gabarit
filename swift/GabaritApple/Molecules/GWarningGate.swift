#if canImport(SwiftUI)
import SwiftUI

public struct GWarningGate<Answers: View>: View {
    let mark: String
    let title: String
    let text: String
    let answers: Answers

    public init(_ mark: String, title: String, text: String, @ViewBuilder answers: () -> Answers) {
        self.mark = mark
        self.title = title
        self.text = text
        self.answers = answers()
    }

    public var body: some View {
        VStack(spacing: 14) {
            Text(mark).font(.system(size: 26, weight: .heavy, design: .rounded)).foregroundStyle(.white)
                .frame(width: 72, height: 72).background(GColor.error, in: Circle())
            Text(title).font(GFont.title3.weight(.semibold)).foregroundStyle(.gInk)
            Text(text).font(GFont.callout).foregroundStyle(.gInk2).multilineTextAlignment(.center)
            HStack(spacing: 10) { answers }
        }
        .frame(maxWidth: 420)
        .padding(.vertical, 28).padding(.horizontal, 22)
        .gContentCard()
        .padding(24)
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .background(.ultraThinMaterial)
    }
}

public struct GViewOnceRow: View {
    let title: String
    let detail: String
    let symbol: String
    let isOpened: Bool

    public init(_ title: String, detail: String, symbol: String, isOpened: Bool) {
        self.title = title
        self.detail = detail
        self.symbol = symbol
        self.isOpened = isOpened
    }

    public var body: some View {
        HStack(spacing: 10) {
            GDashedRing(isOpened ? "checkmark" : symbol, isDashed: !isOpened)
            VStack(alignment: .leading, spacing: 1) {
                Text(title).font(GFont.callout.weight(.medium))
                Text(detail).font(GFont.caption2).opacity(0.75)
            }
        }
    }
}

public struct GThumbnailQuote<Thumbnail: View>: View {
    let title: String
    let text: String
    let thumbnail: Thumbnail

    public init(_ title: String, text: String, @ViewBuilder thumbnail: () -> Thumbnail) {
        self.title = title
        self.text = text
        self.thumbnail = thumbnail()
    }

    public var body: some View {
        HStack(spacing: 8) {
            thumbnail.frame(width: 34, height: 48).clipShape(RoundedRectangle(cornerRadius: 6))
            VStack(alignment: .leading, spacing: 2) {
                Text(title).font(GFont.caption2.weight(.semibold)).foregroundStyle(GColor.accent)
                Text(text).font(GFont.caption).foregroundStyle(GColor.textSecondary).lineLimit(2)
            }
        }
        .padding(8)
        .background(GColor.surface.opacity(0.8), in: RoundedRectangle(cornerRadius: 12))
    }
}
#endif
