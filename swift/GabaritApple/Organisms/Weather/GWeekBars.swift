#if canImport(SwiftUI)
import SwiftUI

/// The days side by side, each from its lowest to its highest temperature on one scale.
public struct GWeekBars: View {
    public struct Day: Equatable, Sendable {
        let name: String
        let spoken: String
        let low: Double
        let high: Double
        let symbol: String

        /// A short name for the eye, the whole day for a screen reader.
        public init(_ name: String, spoken: String, low: Double, high: Double, symbol: String) {
            self.name = name
            self.spoken = spoken
            self.low = low
            self.high = high
            self.symbol = symbol
        }
    }

    let days: [Day]
    @Binding var selected: Int
    @ScaledMetric(relativeTo: .caption) private var label: CGFloat = 20
    @Environment(\.colorScheme) private var scheme

    private let bar: CGFloat = 76

    public init(_ days: [Day], selected: Binding<Int>) {
        self.days = days
        _selected = selected
    }

    public var body: some View {
        let low = days.map(\.low).min() ?? 0, high = days.map(\.high).max() ?? 1
        let step = bar / max(high - low, 1)
        HStack(spacing: 0) {
            ForEach(Array(days.enumerated()), id: \.offset) { at, day in
                Button { selected = at } label: { column(day, high: high, step: step, chosen: at == selected) }
                    .buttonStyle(.plain)
                    .accessibilityLabel(day.spoken)
                    .accessibilityAddTraits(at == selected ? .isSelected : [])
            }
        }
        .sensoryFeedback(.selection, trigger: selected)
    }

    private func column(_ day: Day, high: Double, step: CGFloat, chosen: Bool) -> some View {
        let dark = scheme == .dark
        return VStack(spacing: 6) {
            VStack(spacing: 2) {
                Text("\(Int(day.high.rounded()))°").fontWeight(.semibold).frame(height: label)
                Capsule()
                    .fill(LinearGradient(colors: [GTemperature.color(day.high, dark: dark), GTemperature.color(day.low, dark: dark)],
                                         startPoint: .top, endPoint: .bottom))
                    .frame(width: 10, height: max(10, (day.high - day.low) * step))
                Text("\(Int(day.low.rounded()))°").foregroundStyle(GColor.textSecondary).frame(height: label)
            }
            .padding(.top, (high - day.high) * step)
            .frame(height: bar + 2 * label + 4, alignment: .top)
            GWeatherSymbol(day.symbol).font(.system(size: 15)).frame(height: 20)
            Text(day.name).fontWeight(chosen ? .semibold : .regular)
        }
        .font(GFont.caption.monospacedDigit())
        .foregroundStyle(GColor.textPrimary)
        .lineLimit(1)
        .minimumScaleFactor(0.6)
        .padding(.vertical, 10)
        .frame(maxWidth: .infinity)
        .background {
            if chosen { RoundedRectangle(cornerRadius: GRadius.glass, style: .continuous).fill(GColor.textPrimary.opacity(0.07)) }
        }
        .contentShape(.rect)
    }
}
#endif
