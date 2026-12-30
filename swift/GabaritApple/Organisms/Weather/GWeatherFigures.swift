#if canImport(SwiftUI)
import SwiftUI

/// Measures in a grid: each one large, with a word to understand it.
public struct GWeatherFigures: View {
    public struct Figure {
        let icon: String
        let title: String
        let value: String
        let note: String

        /// `icon`: the name of a system symbol.
        public init(_ title: String, icon: String, value: String, note: String) {
            self.icon = icon
            self.title = title
            self.value = value
            self.note = note
        }
    }

    let figures: [Figure]
    let columns: Int

    public init(_ figures: [Figure], columns: Int) {
        self.figures = figures
        self.columns = max(columns, 1)
    }

    public var body: some View {
        VStack(spacing: 0) {
            ForEach(Array(stride(from: 0, to: figures.count, by: columns)), id: \.self) { start in
                HStack(spacing: 0) {
                    ForEach(start..<start + columns, id: \.self) { index in
                        cell(index < figures.count ? figures[index] : nil)
                            .overlay(alignment: .leading) {
                                if index > start { Rectangle().fill(GColor.textPrimary.opacity(0.09)).frame(width: 1) }
                            }
                    }
                }
                .fixedSize(horizontal: false, vertical: true)
            }
        }
        .padding(.vertical, 6)
        .gContentCard()
    }

    private func cell(_ figure: Figure?) -> some View {
        VStack(alignment: .leading, spacing: 2) {
            if let figure {
                HStack(spacing: 7) {
                    Image(systemName: figure.icon).frame(width: 20)
                    Text(figure.title)
                }
                .font(GFont.subheadline)
                .foregroundStyle(GColor.textSecondary)
                Text(figure.value).font(GFont.title2).foregroundStyle(GColor.textPrimary)
                Text(figure.note).font(GFont.subheadline).foregroundStyle(GColor.textSecondary)
            }
        }
        .lineLimit(1)
        .minimumScaleFactor(0.6)
        .padding(.horizontal, 16)
        .padding(.vertical, 10)
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .leading)
        .accessibilityElement(children: .combine)
    }
}
#endif
