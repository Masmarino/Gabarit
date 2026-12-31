#if canImport(SwiftUI)
import GabaritCommon
import SwiftUI

/// The weather at the top of its page: the temperature, a sentence, a few labels, and the sky drawn large.
public struct GWeatherHeader: View {
    public struct Label {
        let icon: String
        let text: String

        /// `icon`: the name of a system symbol.
        public init(_ text: String, icon: String) {
            self.icon = icon
            self.text = text
        }
    }

    let value: String
    let symbol: String
    let lines: [String]
    let labels: [Label]
    @Environment(\.horizontalSizeClass) private var width
    @Environment(\.dynamicTypeSize) private var type
    @Environment(\.colorScheme) private var scheme

    public init(_ value: String, symbol: String, lines: [String], labels: [Label] = []) {
        self.value = value
        self.symbol = symbol
        self.lines = lines
        self.labels = labels
    }

    public var body: some View {
        let sizes = GWeatherSizes.of(width)
        VStack(alignment: .leading, spacing: 0) {
            Text(value).font(Font(GTextStyles.display, size: sizes.temperature)).lineLimit(1)
            Text(lines.joined(separator: "\n"))
                .font(Font(GTextStyles.title3, size: sizes.sentence))
                .fixedSize(horizontal: false, vertical: true)
                .padding(.trailing, type.isAccessibilitySize ? 0 : sizes.sky * 0.9)
                .accessibilityAddTraits(.isHeader)
            GFlowLayout(spacing: 6) {
                ForEach(labels.indices, id: \.self) { chip(labels[$0], sizes) }
            }
            .padding(.top, 12)
        }
        .foregroundStyle(GColor.textPrimary)
        .frame(maxWidth: .infinity, alignment: .leading)
        .background(alignment: .topTrailing) {
            GWeatherSymbol(symbol).font(.system(size: sizes.sky))
                .opacity(type.isAccessibilitySize ? 0.35 : 1)
                .offset(x: width == .regular ? 0 : 34, y: -4)
                .accessibilityHidden(true)
        }
    }

    private func chip(_ label: Label, _ sizes: GWeatherSizes) -> some View {
        HStack(spacing: 5) {
            Image(systemName: label.icon)
            Text(label.text)
        }
        .font(Font(GTextStyles.subheadline, size: sizes.detail).weight(.medium))
        .lineLimit(1)
        .padding(.horizontal, 9)
        .padding(.vertical, 5)
        .background(.white.opacity(scheme == .dark ? 0.09 : 0.62), in: .rect(cornerRadius: 10, style: .continuous))
        .accessibilityElement(children: .combine)
    }
}
#endif
