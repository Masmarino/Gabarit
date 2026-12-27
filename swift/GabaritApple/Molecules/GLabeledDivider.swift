#if canImport(SwiftUI)
import SwiftUI

public struct GLabeledDivider: View {
    let title: String
    let highlighted: Bool

    public init(_ title: String, highlighted: Bool = false) {
        self.title = title
        self.highlighted = highlighted
    }

    public var body: some View {
        let color = highlighted ? GColor.accent.opacity(0.6) : GColor.hairline
        HStack(spacing: 12) {
            GDivider(color: color)
            Text(title)
                .font(GFont.caption.weight(highlighted ? .semibold : .medium))
                .foregroundStyle(highlighted ? GColor.accentText : GColor.textDiscret)
                .fixedSize()
            GDivider(color: color)
        }
        .padding(.horizontal, 20)
        .padding(.vertical, 10)
        .accessibilityElement(children: .combine)
        .accessibilityAddTraits(.isHeader)
    }
}
#endif
