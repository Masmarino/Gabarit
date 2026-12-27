#if canImport(SwiftUI)
import SwiftUI

public struct GBarTitle: View {
    let title: String
    let subtitle: String?

    public init(title: String, subtitle: String? = nil) {
        self.title = title
        self.subtitle = subtitle
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            Text(title).font(GFont.title3).foregroundStyle(.gInk).lineLimit(1)
            if let subtitle, !subtitle.isEmpty {
                Text(subtitle).font(GFont.caption2).foregroundStyle(.gInk2).lineLimit(1)
            }
        }
        .fixedSize()
        .accessibilityElement(children: .combine)
        .accessibilityAddTraits(.isHeader)
    }
}
#endif
