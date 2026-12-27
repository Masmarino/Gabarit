#if canImport(SwiftUI)
import SwiftUI

public struct GEmptySection<Action: View>: View {
    let symbol: String
    let tint: Color
    let title: String
    let text: String
    let action: Action

    public init(_ symbol: String, tint: Color = GColor.accent, title: String, text: String, @ViewBuilder action: () -> Action = { EmptyView() }) {
        self.symbol = symbol
        self.tint = tint
        self.title = title
        self.text = text
        self.action = action()
    }

    public var body: some View {
        VStack(spacing: 10) {
            GSymbolHalo(symbol, tint: tint)
            Text(title).font(GFont.headline).foregroundStyle(.gInk)
            Text(text).font(GFont.callout).foregroundStyle(.gInk2).multilineTextAlignment(.center)
                .fixedSize(horizontal: false, vertical: true)
                .frame(maxWidth: 360)
            action.padding(.top, 4)
        }
        .frame(maxWidth: .infinity)
        .padding(.vertical, 22)
        .accessibilityElement(children: .combine)
    }
}

public struct GEmptyPane<Action: View>: View {
    let symbol: String
    let glyph: CGFloat
    let title: String
    let text: String
    let textWidth: CGFloat?
    let card: Bool
    let action: Action

    public init(_ symbol: String, glyph: CGFloat = 28, title: String, text: String, textWidth: CGFloat? = nil, card: Bool = false,
                @ViewBuilder action: () -> Action = { EmptyView() }) {
        self.symbol = symbol
        self.glyph = glyph
        self.title = title
        self.text = text
        self.textWidth = textWidth
        self.card = card
        self.action = action()
    }

    public var body: some View {
        let content = VStack(spacing: 12) {
            GFramedSymbol(symbol, glyph: glyph)
            Text(title).font(GFont.title3.weight(.semibold)).foregroundStyle(.gInk)
            Text(text).font(GFont.callout).foregroundStyle(.gInk2).multilineTextAlignment(.center)
                .frame(maxWidth: textWidth)
            action
        }
        if card {
            content.frame(maxWidth: .infinity).padding(.vertical, 28).padding(.horizontal, 18).gContentCard()
        } else {
            content.frame(maxWidth: .infinity, maxHeight: .infinity)
        }
    }
}
#endif
