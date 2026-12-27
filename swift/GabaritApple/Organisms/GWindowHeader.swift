#if canImport(SwiftUI) && os(macOS)
import SwiftUI

public struct GWindowHeader<Icon: View, Trailing: View>: View {
    let title: String
    var subtitle: String?
    var leading: CGFloat
    @ViewBuilder var icon: Icon
    @ViewBuilder var trailing: Trailing

    public init(title: String, subtitle: String? = nil, leading: CGFloat = 16, @ViewBuilder icon: () -> Icon,
                @ViewBuilder trailing: () -> Trailing) {
        self.title = title
        self.subtitle = subtitle
        self.leading = leading
        self.icon = icon()
        self.trailing = trailing()
    }

    public var body: some View {
        HStack(spacing: 10) {
            icon
            VStack(alignment: .leading, spacing: 0) {
                Text(title).font(GFont.headline).foregroundStyle(.gInk).lineLimit(1)
                if let subtitle {
                    Text(subtitle).font(GFont.caption).foregroundStyle(.gInk2).lineLimit(1)
                }
            }
            .accessibilityElement(children: .combine)
            .accessibilityAddTraits(.isHeader)
            Spacer(minLength: 12)
            trailing
        }
        .padding(.leading, leading).padding(.trailing, 14)
        .frame(height: 52)
        .frame(maxWidth: .infinity)
        .zIndex(1)
    }
}
#endif
