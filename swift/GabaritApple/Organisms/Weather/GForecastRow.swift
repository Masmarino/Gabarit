#if canImport(SwiftUI)
import GabaritCommon
import SwiftUI

/// A coming day in a list: its date, its weather in words, its sky from morning to night, its highest and lowest temperature.
/// The label of a button or a link.
public struct GForecastRow: View {
    let name: String
    let date: String
    let symbol: String
    let note: String
    let sky: [String]
    let rain: String
    let high: String
    let low: String
    @Environment(\.horizontalSizeClass) private var width
    @Environment(\.dynamicTypeSize) private var type
    @ScaledMetric(relativeTo: .title3) private var scale: Double = 1

    /// `sky`: the symbols of its parts. `rain`: the chance of it, empty when there is nothing to say.
    public init(_ name: String, date: String, symbol: String, note: String, sky: [String] = [], rain: String = "", high: String, low: String) {
        self.name = name
        self.date = date
        self.symbol = symbol
        self.note = note
        self.sky = sky
        self.rain = rain
        self.high = high
        self.low = low
    }

    public var body: some View {
        let sizes = GWeatherSizes.of(width), drawing = sizes.rowSymbol * scale
        let large = width == .regular, tall = type > .xxLarge
        HStack(spacing: 11) {
            GWeatherSymbol(symbol).font(.system(size: drawing)).frame(width: drawing * 1.35, height: drawing * 1.35)
            VStack(alignment: .leading, spacing: 2) {
                ViewThatFits(in: .horizontal) {
                    HStack(alignment: .firstTextBaseline, spacing: 6) { day(sizes); quantity(sizes) }
                    VStack(alignment: .leading, spacing: 0) { day(sizes); quantity(sizes) }
                }
                Text(note).font(Font(GTextStyles.subheadline, size: sizes.detail)).foregroundStyle(GColor.textSecondary).lineLimit(tall ? 2 : 1)
                // Large letters leave no room beside them.
                if tall { ribbon(sizes, large).padding(.top, 4) }
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            if !tall { ribbon(sizes, large) }
            Text(high).font(Font(GTextStyles.title3, size: sizes.high)).foregroundStyle(GColor.textPrimary).fixedSize()
                .frame(minWidth: sizes.high * 1.9 * scale, alignment: .trailing)
            Text(low).font(Font(GTextStyles.title3, size: sizes.low)).foregroundStyle(GColor.textSecondary).fixedSize()
                .frame(minWidth: sizes.low * 1.7 * scale, alignment: .trailing)
        }
        .padding(.horizontal, 12)
        .padding(.vertical, large ? 10 : 8)
        .contentShape(.rect)
        .accessibilityElement(children: .ignore)
        .accessibilityLabel([name, date, note, rain, high, low].filter { !$0.isEmpty }.joined(separator: ", "))
    }

    private func day(_ sizes: GWeatherSizes) -> some View {
        Text(name).font(Font(GTextStyles.headline, size: sizes.name)).foregroundStyle(GColor.textPrimary).lineLimit(1).fixedSize()
    }

    private func quantity(_ sizes: GWeatherSizes) -> some View {
        Text(date).font(Font(GTextStyles.subheadline, size: sizes.detail)).foregroundStyle(GColor.textSecondary).lineLimit(1).fixedSize()
    }

    private func ribbon(_ sizes: GWeatherSizes, _ large: Bool) -> some View {
        VStack(alignment: .leading, spacing: 3) {
            if !rain.isEmpty {
                Text(rain).font(Font(GTextStyles.subheadline, size: sizes.small).weight(.semibold)).foregroundStyle(Color(GWeatherTone.rainText)).fixedSize()
            }
            if !sky.isEmpty { GSkyRibbon(sky, height: 7) }
        }
        .frame(width: large ? 84 : 62)
    }
}
#endif
