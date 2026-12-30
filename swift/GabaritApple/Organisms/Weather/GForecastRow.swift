#if canImport(SwiftUI)
import GabaritCommon
import SwiftUI

/// A coming day in a list: its date, its weather in words, its highest and lowest temperature. The label of a button or a link.
public struct GForecastRow: View {
    let name: String
    let date: String
    let symbol: String
    let note: String
    let rain: String
    let high: String
    let low: String
    @ScaledMetric(relativeTo: .title3) private var lowWidth: Double = 36

    /// `rain`: the chance of it, empty when there is nothing to say.
    public init(_ name: String, date: String, symbol: String, note: String, rain: String = "", high: String, low: String) {
        self.name = name
        self.date = date
        self.symbol = symbol
        self.note = note
        self.rain = rain
        self.high = high
        self.low = low
    }

    public var body: some View {
        HStack(spacing: 12) {
            GWeatherSymbol(symbol).font(.system(size: 27)).frame(width: 38, height: 38)
            VStack(alignment: .leading, spacing: 2) {
                HStack(alignment: .firstTextBaseline, spacing: 6) {
                    Text(name).font(GFont.headline).foregroundStyle(GColor.textPrimary).layoutPriority(1)
                    Text(date).font(GFont.subheadline).foregroundStyle(GColor.textSecondary)
                }
                HStack(alignment: .firstTextBaseline, spacing: 6) {
                    Text(note).font(GFont.subheadline).foregroundStyle(GColor.textSecondary)
                    if !rain.isEmpty {
                        Text(rain).font(GFont.subheadline.weight(.semibold)).foregroundStyle(Color(GWeatherTone.rainText)).fixedSize()
                    }
                }
            }
            .lineLimit(1)
            Spacer(minLength: 4)
            Text(high).font(GFont.title2).foregroundStyle(GColor.textPrimary).fixedSize()
            Text(low).font(Font(GTextStyles.title3, size: 18)).foregroundStyle(GColor.textSecondary).fixedSize()
                .frame(width: lowWidth, alignment: .trailing)
        }
        .padding(.horizontal, 12)
        .padding(.vertical, 9)
        .contentShape(.rect)
        .accessibilityElement(children: .ignore)
        .accessibilityLabel([name, date, note, rain, high, low].filter { !$0.isEmpty }.joined(separator: ", "))
    }
}
#endif
