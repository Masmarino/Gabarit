#if canImport(SwiftUI)
import SwiftUI

public struct GMediaHeader<Cover: View, Actions: View>: View {
    let title: String
    let detail: String
    let kind: String?
    let glow: Color
    let isWide: Bool
    let cover: (CGFloat) -> Cover
    let actions: Actions

    public init(_ title: String, detail: String = "", kind: String? = nil, glow: Color, isWide: Bool = false,
                @ViewBuilder cover: @escaping (CGFloat) -> Cover, @ViewBuilder actions: () -> Actions) {
        self.title = title
        self.detail = detail
        self.kind = kind
        self.glow = glow
        self.isWide = isWide
        self.cover = cover
        self.actions = actions()
    }

    public var body: some View {
        if isWide {
            HStack(alignment: .center, spacing: 28) {
                cover(208)
                    .shadow(color: glow.opacity(0.28), radius: 18, y: 8)
                VStack(alignment: .leading, spacing: 6) {
                    if let kind {
                        Text(kind).font(GFont.caption.weight(.semibold)).foregroundStyle(.gInk2)
                    }
                    Text(title).font(GFont.largeTitle).foregroundStyle(.gInk).lineLimit(3)
                        .fixedSize(horizontal: false, vertical: true)
                        .accessibilityAddTraits(.isHeader)
                    if !detail.isEmpty {
                        Text(detail).font(GFont.callout.weight(.medium)).foregroundStyle(GColor.accentText).lineLimit(2)
                    }
                    HStack(spacing: 8) { actions }
                        .labelStyle(.titleAndIcon)
                        .padding(.top, 12)
                }
                Spacer(minLength: 0)
            }
            .padding(.bottom, 12)
        } else {
            VStack(spacing: 10) {
                cover(230)
                    .shadow(color: glow.opacity(0.45), radius: 22, y: 10)
                Text(title).font(GFont.title2.weight(.bold)).foregroundStyle(.gInk).multilineTextAlignment(.center)
                if !detail.isEmpty { Text(detail).font(GFont.callout).foregroundStyle(.gAccentText).multilineTextAlignment(.center) }
                HStack(spacing: 12) { actions }
                    .padding(.top, 4)
            }
            .frame(maxWidth: .infinity)
            .padding(.top, 8)
        }
    }
}
#endif
