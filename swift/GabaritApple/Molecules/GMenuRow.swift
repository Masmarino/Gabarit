#if canImport(SwiftUI)
import SwiftUI

public struct GMenuRow<Icon: View, Value: View>: View {
    let title: String
    let icon: Icon
    let value: Value

    public init(_ title: String, @ViewBuilder icon: () -> Icon, @ViewBuilder value: () -> Value) {
        self.title = title
        self.icon = icon()
        self.value = value()
    }

    public var body: some View {
        HStack(spacing: 12) {
            icon.accessibilityHidden(true)
            HStack(spacing: 0) {
                Text(title).font(GFont.body).foregroundStyle(.gInk).lineLimit(1).layoutPriority(1)
                Spacer(minLength: 10)
                value.font(GFont.body).foregroundStyle(.gInk2).lineLimit(1).minimumScaleFactor(0.75)
            }
            GChevron()
        }
        .contentShape(Rectangle())
    }
}

public extension GMenuRow where Icon == GIconTile {
    init(_ title: String, symbol: String, color: Color, @ViewBuilder value: () -> Value = { EmptyView() }) {
        self.init(title, icon: { GIconTile(symbol, color: color) }, value: value)
    }
}
#endif
