#if canImport(SwiftUI)
import SwiftUI

public struct GProfileBlock<Content: View>: View {
    let insets: CGSize
    let fills: Bool
    let content: Content

    public init(insets: CGSize = CGSize(width: 12, height: 12), fills: Bool = true, @ViewBuilder content: () -> Content) {
        self.insets = insets
        self.fills = fills
        self.content = content()
    }

    public var body: some View {
        content
            .padding(.horizontal, insets.width).padding(.vertical, insets.height)
            .frame(maxWidth: fills ? .infinity : nil, alignment: .leading)
            .gPlate(GColor.track.opacity(0.6))
    }
}

public struct GProfileNote: View {
    let text: String

    public init(_ text: String) { self.text = text }

    public var body: some View {
        HStack(alignment: .top, spacing: 8) {
            Image(systemName: "note.text").foregroundStyle(GColor.textDiscret)
            Text(text).font(GFont.caption).foregroundStyle(GColor.textSecondary).multilineTextAlignment(.leading)
            Spacer(minLength: 0)
        }
        .padding(10)
        .gPlate(GColor.warning.opacity(0.10), radius: GRadius.md)
    }
}
#endif
