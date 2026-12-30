#if canImport(SwiftUI)
import GabaritCommon
import SwiftUI

/// A few hours side by side, on one card.
public struct GForecastHours: View {
    public struct Hour {
        let name: String
        let symbol: String
        let value: String
        let rain: String
        let current: Bool

        /// `rain`: empty when there is nothing to say.
        public init(_ name: String, symbol: String, value: String, rain: String = "", current: Bool = false) {
            self.name = name
            self.symbol = symbol
            self.value = value
            self.rain = rain
            self.current = current
        }
    }

    let hours: [Hour]

    public init(_ hours: [Hour]) { self.hours = hours }

    public var body: some View {
        // Large letters scroll sideways instead of shrinking.
        ViewThatFits(in: .horizontal) {
            row
            ScrollView(.horizontal) { row }.scrollIndicators(.hidden)
        }
        .padding(.vertical, 14)
        .gContentCard()
    }

    private var row: some View {
        let wet = hours.contains { !$0.rain.isEmpty }
        return HStack(spacing: 0) {
            ForEach(hours.indices, id: \.self) { index in
                let hour = hours[index]
                VStack(spacing: 6) {
                    Text(hour.name).font(hour.current ? GFont.subheadline.weight(.semibold) : GFont.subheadline)
                        .foregroundStyle(hour.current ? GColor.accentText : GColor.textPrimary)
                    GWeatherSymbol(hour.symbol).font(.system(size: 24)).frame(height: 32)
                    Text(hour.value).font(GFont.title3).foregroundStyle(GColor.textPrimary)
                    if wet {
                        Text(hour.rain.isEmpty ? " " : hour.rain).font(GFont.footnote.weight(.semibold)).foregroundStyle(Color(GWeatherTone.rainText))
                    }
                }
                .fixedSize()
                .padding(.horizontal, 4)
                .frame(maxWidth: .infinity)
                .accessibilityElement(children: .combine)
            }
        }
        .padding(.horizontal, 8)
    }
}
#endif
