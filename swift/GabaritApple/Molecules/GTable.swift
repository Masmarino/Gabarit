#if canImport(SwiftUI)
import SwiftUI

public struct GTable<Rows: View>: View {
    let rows: Rows

    public init(@ViewBuilder rows: () -> Rows) { self.rows = rows() }

    public var body: some View {
        ScrollView(.horizontal, showsIndicators: false) {
            Grid(alignment: .topLeading, horizontalSpacing: 0, verticalSpacing: 0) { rows }
                .clipShape(RoundedRectangle(cornerRadius: 8, style: .continuous))
                .overlay(RoundedRectangle(cornerRadius: 8, style: .continuous).strokeBorder(GColor.hairline, lineWidth: 0.5))
        }
        .scrollBounceBehavior(.basedOnSize)
    }
}

public struct GTableCell: View {
    let text: Text
    let alignment: HorizontalAlignment
    let isHeader: Bool

    public init(_ text: Text, alignment: HorizontalAlignment = .leading, isHeader: Bool = false) {
        self.text = text
        self.alignment = alignment
        self.isHeader = isHeader
    }

    public var body: some View {
        text
            .font(isHeader ? GFont.callout.weight(.semibold) : GFont.callout)
            .multilineTextAlignment(alignment == .center ? .center : alignment == .trailing ? .trailing : .leading)
            .frame(minWidth: 72, maxWidth: 240, minHeight: 34, alignment: Alignment(horizontal: alignment, vertical: .center))
            .padding(.horizontal, 8).padding(.vertical, 4)
            .background(isHeader ? GColor.track : Color.clear)
            .overlay(Rectangle().strokeBorder(GColor.hairline, lineWidth: 0.5))
            .contentShape(Rectangle())
    }
}
#endif
