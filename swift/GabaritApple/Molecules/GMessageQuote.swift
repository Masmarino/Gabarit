#if canImport(SwiftUI)
import SwiftUI

public struct GMessageQuote<Extract: View>: View {
    let author: String
    let onInk: Bool
    let thumbnail: Image?
    let description: String
    let extract: Extract

    public init(author: String, onInk: Bool, thumbnail: Image? = nil, description: String, @ViewBuilder extract: () -> Extract) {
        self.author = author
        self.onInk = onInk
        self.thumbnail = thumbnail
        self.description = description
        self.extract = extract()
    }

    public var body: some View {
        HStack(spacing: 8) {
            GColorBar(onInk ? Color.white.opacity(0.6) : GColor.accent)
            VStack(alignment: .leading, spacing: 0) {
                Text(author).font(GFont.caption.weight(.semibold))
                    .foregroundStyle(onInk ? Color.white.opacity(0.9) : GColor.accentText)
                extract.font(GFont.callout).lineLimit(2)
                    .foregroundStyle(onInk ? Color.white.opacity(0.75) : GColor.textSecondary)
            }
            Spacer(minLength: 0)
            if let thumbnail {
                GEntityIcon(image: thumbnail, size: 34, radius: GRadius.xs) { EmptyView() }
            }
        }
        .fixedSize(horizontal: false, vertical: true)
        .padding(6)
        .background(onInk ? Color.white.opacity(0.10) : GColor.track.opacity(0.6),
                    in: RoundedRectangle(cornerRadius: GRadius.md, style: .continuous))
        .accessibilityElement(children: .combine)
        .accessibilityLabel(description)
    }
}

public struct GReplyBar<Extract: View>: View {
    let title: String
    let thumbnail: Image?
    let description: String
    let cancelTitle: String
    let extract: Extract
    let onCancel: () -> Void

    public init(_ title: String, thumbnail: Image? = nil, description: String, cancelTitle: String,
                @ViewBuilder extract: () -> Extract, onCancel: @escaping () -> Void) {
        self.title = title
        self.thumbnail = thumbnail
        self.description = description
        self.cancelTitle = cancelTitle
        self.extract = extract()
        self.onCancel = onCancel
    }

    public var body: some View {
        HStack(spacing: 10) {
            GColorBar(GColor.accent, radius: 1.5)
            Image(systemName: "arrowshape.turn.up.left").font(GFont.callout).foregroundStyle(GColor.accentText)
                .accessibilityHidden(true)
            VStack(alignment: .leading, spacing: 0) {
                Text(title).font(GFont.caption.weight(.semibold)).foregroundStyle(GColor.accentText)
                extract.font(GFont.callout).foregroundStyle(.gInk2).lineLimit(1)
                    .accessibilityLabel(description)
            }
            Spacer(minLength: 0)
            if let thumbnail {
                GEntityIcon(image: thumbnail, size: 36, radius: GRadius.sm) { EmptyView() }
            }
            GDismissButton(cancelTitle, action: onCancel)
        }
        .fixedSize(horizontal: false, vertical: true)
        .padding(.horizontal, 12).padding(.vertical, 8)
        .gSurface(RoundedRectangle(cornerRadius: GRadius.lg, style: .continuous))
    }
}
#endif
