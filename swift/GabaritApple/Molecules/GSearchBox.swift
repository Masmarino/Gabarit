#if canImport(SwiftUI)
import SwiftUI

public struct GSearchBox: View {
    @Binding var text: String
    let prompt: String
    let isBusy: Bool
    let clearTitle: String

    public init(text: Binding<String>, prompt: String, isBusy: Bool = false, clearTitle: String) {
        _text = text
        self.prompt = prompt
        self.isBusy = isBusy
        self.clearTitle = clearTitle
    }

    public var body: some View {
        HStack(spacing: 8) {
            Image(systemName: "magnifyingglass").foregroundStyle(.gAccentText)
            TextField(prompt, text: $text).textFieldStyle(.plain).foregroundStyle(.gInk)
                .submitLabel(.search).autocorrectionDisabled()
            if isBusy { ProgressView().controlSize(.small) }
            if !text.isEmpty {
                Button { text = "" } label: { Image(systemName: "xmark.circle.fill").foregroundStyle(.gInk2) }
                    .accessibilityLabel(clearTitle)
            }
        }
        .padding(.horizontal, 14).frame(height: 44)
        .gSurface(GControlShape())
    }
}

public struct GPointLine: View {
    let symbol: String
    let title: String
    let text: String
    let spacing: CGFloat

    public init(_ symbol: String, title: String, text: String, spacing: CGFloat = 3) {
        self.symbol = symbol
        self.title = title
        self.text = text
        self.spacing = spacing
    }

    public var body: some View {
        HStack(alignment: .top, spacing: 12) {
            Image(systemName: symbol).font(.system(size: 16, weight: .medium)).foregroundStyle(.gAccentText).frame(width: 24)
            VStack(alignment: .leading, spacing: spacing) {
                Text(title).font(GFont.body.weight(.medium)).foregroundStyle(.gInk)
                Text(text).font(GFont.caption).foregroundStyle(.gInk2).fixedSize(horizontal: false, vertical: true)
            }
        }
        .padding(.vertical, spacing)
        .accessibilityElement(children: .combine)
    }
}
#endif
