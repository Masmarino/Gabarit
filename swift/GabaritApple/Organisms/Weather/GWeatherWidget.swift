#if canImport(SwiftUI)
import GabaritCommon
import SwiftUI

/// The weather on a home screen or a desktop. Its ground is `GWeatherWidget.ground(_:at:)`, left to the widget's container.
public struct GWeatherWidget: View {
    public enum Size: Sendable { case small, medium, large }

    let glance: GWeatherGlance?
    let date: Date
    let size: Size
    let now: String
    let empty: String

    /// `now`: the name of the hour in progress. `empty`: what to say without a forecast.
    public init(_ glance: GWeatherGlance?, at date: Date, size: Size, now: String, empty: String) {
        self.glance = glance
        self.date = date
        self.size = size
        self.now = now
        self.empty = empty
    }

    public static func ground(_ glance: GWeatherGlance?, at date: Date) -> Color {
        Color(GWeatherTone(symbol: glance?.hours(from: date).first?.symbol ?? "cloud.fill").ground)
    }

    public var body: some View {
        if let glance, let hour = glance.hours(from: date).first {
            Group {
                switch size {
                case .small: small(glance, hour)
                case .medium: VStack(alignment: .leading, spacing: 0) { header(glance, hour); Spacer(minLength: 6); hours(glance) }
                case .large:
                    VStack(alignment: .leading, spacing: 0) {
                        header(glance, hour)
                        Spacer(minLength: 10)
                        hours(glance)
                        Spacer(minLength: 10)
                        days(glance)
                    }
                }
            }
            .foregroundStyle(GColor.textPrimary)
        } else {
            VStack(spacing: 8) {
                GWeatherSymbol("cloud.sun.fill").font(.system(size: 32))
                Text(empty).font(GFont.footnote).foregroundStyle(GColor.textPrimary).multilineTextAlignment(.center)
            }
            .frame(maxWidth: .infinity, maxHeight: .infinity)
        }
    }

    private func small(_ glance: GWeatherGlance, _ hour: GWeatherGlance.Hour) -> some View {
        VStack(alignment: .leading, spacing: 0) {
            Text(glance.place).font(Font(GTextStyles.headline, size: 14)).lineLimit(1)
            HStack(spacing: 4) {
                temperature(hour, 42)
                Spacer(minLength: 0)
                GWeatherSymbol(hour.symbol).font(.system(size: 34))
            }
            Spacer(minLength: 4)
            Text(hour.sky).font(Font(GTextStyles.headline, size: 14)).lineLimit(1).minimumScaleFactor(0.8)
            Text(hour.next).font(GFont.footnote).lineLimit(2).minimumScaleFactor(0.8)
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
        .accessibilityElement(children: .combine)
    }

    private func header(_ glance: GWeatherGlance, _ hour: GWeatherGlance.Hour) -> some View {
        HStack(spacing: 12) {
            temperature(hour, 42)
            GWeatherSymbol(hour.symbol).font(.system(size: 34))
            VStack(alignment: .leading, spacing: 1) {
                Text(glance.place).font(GFont.footnote).lineLimit(1)
                Text(hour.sky).font(Font(GTextStyles.headline, size: 15)).lineLimit(1)
                if !hour.next.isEmpty { Text(hour.next).font(GFont.footnote).lineLimit(1) }
            }
            .minimumScaleFactor(0.75)
            Spacer(minLength: 0)
        }
        .accessibilityElement(children: .combine)
    }

    private func temperature(_ hour: GWeatherGlance.Hour, _ points: CGFloat) -> some View {
        Text("\(hour.temperature)°").font(Font(GTextStyles.display, size: points)).lineLimit(1).fixedSize()
    }

    private func hours(_ glance: GWeatherGlance) -> some View {
        let shown = Array(glance.hours(from: date).prefix(6))
        let wet = shown.contains { $0.rain >= Self.worthSaying }
        return HStack(spacing: 0) {
            ForEach(shown, id: \.start) { hour in
                VStack(spacing: 2) {
                    Text(hour.start == shown[0].start ? now : hour.start.formatted(.dateTime.hour())).font(GFont.caption)
                    GWeatherSymbol(hour.symbol).font(.system(size: 17)).frame(height: 21)
                    Text("\(hour.temperature)°").font(Font(GTextStyles.headline, size: 15))
                    if wet { Text(rain(hour.rain)).font(GFont.caption.weight(.semibold)).foregroundStyle(Color(GWeatherTone.rainText)) }
                }
                .lineLimit(1)
                .minimumScaleFactor(0.7)
                .frame(maxWidth: .infinity)
                .accessibilityElement(children: .combine)
            }
        }
    }

    private func days(_ glance: GWeatherGlance) -> some View {
        VStack(spacing: 7) {
            ForEach(glance.days(after: date).prefix(5), id: \.start) { day in
                HStack(spacing: 8) {
                    GWeatherSymbol(day.symbol).font(.system(size: 17)).frame(width: 26)
                    Text(day.name).font(Font(GTextStyles.headline, size: 15))
                    Text(rain(day.rain)).font(GFont.footnote.weight(.semibold)).foregroundStyle(Color(GWeatherTone.rainText))
                    Spacer(minLength: 4)
                    Text("\(day.high)°").font(Font(GTextStyles.headline, size: 15))
                    Text("\(day.low)°").font(GFont.subheadline).frame(width: 34, alignment: .trailing)
                }
                .lineLimit(1)
                .accessibilityElement(children: .combine)
            }
        }
    }

    private static let worthSaying = 20

    private func rain(_ chance: Int) -> String { chance >= Self.worthSaying ? (Double(chance) / 100).formatted(.percent) : " " }
}
#endif
