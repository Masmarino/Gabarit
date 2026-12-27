#if canImport(SwiftUI)
import SwiftUI

public struct GPageTitle: View {
    let title: String
    let summary: String
    #if os(macOS)
    public static var font: Font { GFont.largeTitle }
    #else
    public static var font: Font { GFont.title }
    #endif

    public init(title: String, summary: String) {
        self.title = title
        self.summary = summary
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: 6) {
            Text(title).font(Self.font).foregroundStyle(.gInk)
                .accessibilityAddTraits(.isHeader)
            if !summary.isEmpty {
                Text(summary).font(GFont.body).foregroundStyle(.gInk2)
                    .fixedSize(horizontal: false, vertical: true)
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }
}
#endif
