#if canImport(SwiftUI)
import SwiftUI

public struct GPageBand<Accessory: View>: View {
    let symbol: String
    let title: String
    let summary: String
    var top: CGFloat
    @ViewBuilder var accessory: Accessory

    public init(symbol: String, title: String, summary: String, top: CGFloat = 6, @ViewBuilder accessory: () -> Accessory) {
        self.symbol = symbol
        self.title = title
        self.summary = summary
        self.top = top
        self.accessory = accessory()
    }

    public var body: some View {
        HStack(spacing: 14) {
            Image(systemName: symbol)
                .font(.system(size: 22))
                .foregroundStyle(.gInk)
                .frame(width: 48, height: 48)
                .gGlass(.thin, in: RoundedRectangle(cornerRadius: GRadius.row, style: .continuous))
                .accessibilityHidden(true)
            VStack(alignment: .leading, spacing: 3) {
                Text(title).font(GFont.title2).foregroundStyle(.gInk)
                    .accessibilityAddTraits(.isHeader)
                Text(summary).font(GFont.subheadline).foregroundStyle(.gInk2)
                    .fixedSize(horizontal: false, vertical: true)
            }
            Spacer(minLength: 0)
            accessory
        }
        .padding(.horizontal, 20)
        .padding(.top, top)
        .padding(.bottom, 18)
        .frame(maxWidth: .infinity, alignment: .leading)
    }
}

public extension GPageBand where Accessory == EmptyView {
    init(symbol: String, title: String, summary: String, top: CGFloat = 6) {
        self.init(symbol: symbol, title: title, summary: summary, top: top) { EmptyView() }
    }
}
#endif
