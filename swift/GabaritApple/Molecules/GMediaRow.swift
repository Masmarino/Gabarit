#if canImport(SwiftUI)
import SwiftUI

public struct GCoverTile<Cover: View>: View {
    let title: String
    let detail: String?
    let width: CGFloat?
    let isLarge: Bool
    let cover: Cover

    public init(_ title: String, detail: String? = nil, width: CGFloat? = nil, isLarge: Bool = false, @ViewBuilder cover: () -> Cover) {
        self.title = title
        self.detail = detail
        self.width = width
        self.isLarge = isLarge
        self.cover = cover()
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: 5) {
            cover
            Text(title).font(isLarge ? GFont.subheadline.weight(.semibold) : GFont.footnote.weight(.medium)).foregroundStyle(.gInk).lineLimit(1)
            if let detail {
                Text(detail).font(isLarge ? GFont.footnote : GFont.caption2).foregroundStyle(.gInk2).lineLimit(1)
            }
        }
        .frame(width: width)
    }
}

public struct GCoverRow<Cover: View>: View {
    let title: String
    let detail: String?
    let cover: Cover

    public init(_ title: String, detail: String? = nil, @ViewBuilder cover: () -> Cover) {
        self.title = title
        self.detail = detail
        self.cover = cover()
    }

    public var body: some View {
        HStack(spacing: 12) {
            cover
            VStack(alignment: .leading, spacing: 2) {
                Text(title).foregroundStyle(.gInk).lineLimit(1)
                if let detail { Text(detail).font(GFont.caption).foregroundStyle(.gInk2).lineLimit(1) }
            }
            Spacer()
            GChevron()
        }
        .padding(.vertical, 4)
        .contentShape(Rectangle())
    }
}

public struct GMediaRow<Cover: View>: View {
    let title: String
    let detail: String
    let number: Int?
    let duration: String?
    let isPlaying: Bool
    let isWide: Bool
    let help: String
    let cover: (CGFloat) -> Cover
    let action: () -> Void
    @State private var hovering = false

    public init(_ title: String, detail: String = "", number: Int? = nil, duration: String? = nil, isPlaying: Bool = false, isWide: Bool = false,
                help: String = "", @ViewBuilder cover: @escaping (CGFloat) -> Cover, action: @escaping () -> Void) {
        self.title = title
        self.detail = detail
        self.number = number
        self.duration = duration
        self.isPlaying = isPlaying
        self.isWide = isWide
        self.help = help
        self.cover = cover
        self.action = action
    }

    public var body: some View {
        Button(action: action) {
            if isWide { wide } else { compact }
        }
        .buttonStyle(.plain)
    }

    private var compact: some View {
        HStack(spacing: 12) {
            if let number {
                Text("\(number)").font(GFont.callout.monospacedDigit()).foregroundStyle(.gInk2).frame(width: 26)
            } else {
                cover(46)
            }
            VStack(alignment: .leading, spacing: 2) {
                Text(title).foregroundStyle(isPlaying ? GColor.accent : GColor.textPrimary).lineLimit(1)
                if !detail.isEmpty { Text(detail).font(GFont.caption).foregroundStyle(.gInk2).lineLimit(1) }
            }
            Spacer()
            if isPlaying {
                Image(systemName: "waveform").foregroundStyle(.gAccentText).symbolEffect(.variableColor.iterative)
            } else if let duration {
                Text(duration).font(GFont.caption.monospacedDigit()).foregroundStyle(.gInk2)
            }
        }
        .padding(.vertical, 6)
        .contentShape(Rectangle())
    }

    private var wide: some View {
        HStack(spacing: 12) {
            if let number {
                Group {
                    if isPlaying {
                        Image(systemName: "waveform").foregroundStyle(GColor.accentText).symbolEffect(.variableColor.iterative)
                    } else if hovering {
                        Image(systemName: "play.fill").foregroundStyle(.gInk)
                    } else {
                        Text("\(number)").font(GFont.callout.monospacedDigit()).foregroundStyle(.gInk2)
                    }
                }
                .font(GFont.caption)
                .frame(width: 24)
            } else {
                cover(40)
                    .overlay {
                        if hovering || isPlaying {
                            RoundedRectangle(cornerRadius: 4, style: .continuous).fill(.black.opacity(0.35))
                            Image(systemName: isPlaying ? "waveform" : "play.fill").font(GFont.caption).foregroundStyle(.white)
                        }
                    }
            }
            VStack(alignment: .leading, spacing: 1) {
                Text(title).font(GFont.body).foregroundStyle(isPlaying ? GColor.accentText : GColor.textPrimary).lineLimit(1)
                if !detail.isEmpty { Text(detail).font(GFont.caption).foregroundStyle(.gInk2).lineLimit(1) }
            }
            Spacer(minLength: 12)
            Text(duration ?? "")
                .font(GFont.callout.monospacedDigit()).foregroundStyle(.gInk2)
                .frame(width: 52, alignment: .trailing)
        }
        .padding(.horizontal, 10)
        .frame(minHeight: number == nil ? 52 : 40)
        .background(hovering ? GColor.rowHover : Color.clear, in: .rect(cornerRadius: GRadius.sm))
        .contentShape(Rectangle())
        .onHover { hovering = $0 }
        .gPointer()
        .help(help)
    }
}

public struct GMediaTile<Content: View>: View {
    let isBusy: Bool
    let content: Content

    public init(isBusy: Bool = false, @ViewBuilder content: () -> Content) {
        self.isBusy = isBusy
        self.content = content()
    }

    public var body: some View {
        GColor.track
            .frame(maxWidth: .infinity)
            .frame(height: 112)
            .overlay { content }
            .overlay {
                if isBusy {
                    Color.black.opacity(0.35)
                    ProgressView().tint(.white)
                }
            }
            .clipShape(RoundedRectangle(cornerRadius: 10, style: .continuous))
            .contentShape(Rectangle())
    }
}
#endif
