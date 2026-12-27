#if canImport(SwiftUI)
import SwiftUI

public struct GNowLine: View {
    public init() {}

    public var body: some View {
        HStack(spacing: 0) {
            GDot(.red)
            Rectangle().fill(.red).frame(height: 1.5)
        }
    }
}

public struct GDayTitle: View {
    let name: String
    let date: String
    let isToday: Bool

    public init(_ name: String, date: String, isToday: Bool = false) {
        self.name = name
        self.date = date
        self.isToday = isToday
    }

    public var body: some View {
        HStack(alignment: .firstTextBaseline, spacing: 8) {
            Text(name).font(GFont.headline)
                .foregroundStyle(isToday ? AnyShapeStyle(GAccentStyle.gAccent) : AnyShapeStyle(.gInk))
            Text(date).font(GFont.callout).foregroundStyle(.gInk2)
        }
        .padding(.leading, 4)
        .accessibilityElement(children: .combine)
        .accessibilityAddTraits(.isHeader)
    }
}
#endif
