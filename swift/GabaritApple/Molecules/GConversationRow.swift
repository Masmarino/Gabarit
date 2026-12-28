#if canImport(SwiftUI)
import SwiftUI

public struct GConversationRow<Photo: View, Extract: View, Trailing: View>: View {
    let title: String
    let when: String?
    let isUnread: Bool
    let muted: String?
    let photo: Photo
    let extract: Extract
    let trailing: Trailing
    @Environment(\.gControlFace) private var face

    public init(_ title: String, when: String?, isUnread: Bool = false, muted: String? = nil, @ViewBuilder photo: () -> Photo,
                @ViewBuilder extract: () -> Extract, @ViewBuilder trailing: () -> Trailing = { EmptyView() }) {
        self.title = title
        self.when = when
        self.isUnread = isUnread
        self.muted = muted
        self.photo = photo()
        self.extract = extract()
        self.trailing = trailing()
    }

    public var body: some View {
        HStack(spacing: 12) {
            photo.frame(width: face.rowPhoto, height: face.rowPhoto)
            VStack(alignment: .leading, spacing: 3) {
                HStack(alignment: .firstTextBaseline, spacing: 8) {
                    Text(title)
                        .font(GFont.body.weight(isUnread ? .bold : .semibold))
                        .foregroundStyle(.gInk)
                        .lineLimit(1)
                    Spacer(minLength: 4)
                    if let muted {
                        Image(systemName: "bell.slash.fill").font(GFont.caption2).foregroundStyle(.gInk2)
                            .accessibilityLabel(muted)
                    }
                    if let when {
                        Text(when)
                            .font(GFont.caption.weight(isUnread ? .semibold : .regular).monospacedDigit())
                            .foregroundStyle(isUnread ? GColor.accentText : GColor.textDiscret)
                    }
                }
                HStack(alignment: .top, spacing: 8) {
                    extract
                        .frame(maxWidth: .infinity, alignment: .leading)
                    trailing
                }
            }
        }
        .padding(.vertical, 6)
        .accessibilityElement(children: .combine)
    }
}
#endif
