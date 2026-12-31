#if canImport(SwiftUI)
import GabaritCommon
import SwiftUI

/// Where a measure stands. Shares go from 0 to 1.
public enum GWeatherGauge: Equatable, Sendable {
    case level(Double)
    /// The same, in the colour of water.
    case water(Double)
    /// On the scale of the harm of the sun.
    case harm(Double)
    /// The sun between its rise and its set in the day, and the time it is.
    case daylight(rise: Double, set: Double, now: Double?)
    /// Where the wind blows to, in degrees from the north.
    case wind(Double)
}

/// Measures in a grid: each one on its card, with a word and a gauge to understand it.
public struct GWeatherFigures: View {
    public struct Figure {
        let title: String
        let value: String
        let note: String
        let gauge: GWeatherGauge?

        public init(_ title: String, value: String, note: String, gauge: GWeatherGauge? = nil) {
            self.title = title
            self.value = value
            self.note = note
            self.gauge = gauge
        }
    }

    let figures: [Figure]
    let columns: Int
    @Environment(\.horizontalSizeClass) private var width

    public init(_ figures: [Figure], columns: Int) {
        self.figures = figures
        self.columns = max(columns, 1)
    }

    public var body: some View {
        VStack(spacing: 10) {
            ForEach(Array(stride(from: 0, to: figures.count, by: columns)), id: \.self) { start in
                HStack(spacing: 10) {
                    ForEach(start..<start + columns, id: \.self) { index in
                        if index < figures.count { cell(figures[index]) } else { Color.clear }
                    }
                }
                .fixedSize(horizontal: false, vertical: true)
            }
        }
    }

    private func cell(_ figure: Figure) -> some View {
        let sizes = GWeatherSizes.of(width)
        return VStack(alignment: .leading, spacing: 2) {
            Text(figure.title).font(Font(GTextStyles.subheadline, size: sizes.detail)).foregroundStyle(GColor.textSecondary)
            Text(figure.value).font(Font(GTextStyles.title3, size: sizes.figure)).foregroundStyle(GColor.textPrimary)
            Text(figure.note).font(Font(GTextStyles.subheadline, size: sizes.detail)).foregroundStyle(GColor.textSecondary)
            Spacer(minLength: 0)
            if let gauge = figure.gauge, !gauge.isWind { GWeatherTrack(gauge: gauge).padding(.top, 9) }
        }
        .lineLimit(1)
        .minimumScaleFactor(0.6)
        .padding(.horizontal, 14)
        .padding(.top, 12)
        .padding(.bottom, 14)
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .leading)
        .overlay(alignment: .topTrailing) {
            if case .wind(let angle) = figure.gauge { GWindCompass(angle: angle).padding(11) }
        }
        .gContentCard()
        .accessibilityElement(children: .combine)
    }
}

private extension GWeatherGauge {
    var isWind: Bool { if case .wind = self { true } else { false } }
}

private struct GWeatherTrack: View {
    let gauge: GWeatherGauge

    private static let height = 5.0, knob = 11.0
    /// From none to extreme.
    private static let harm = [0x53B56A, 0xF0C53A, 0xEE8434, 0xD5455B, 0x8C55C9].map { Color(GRGBA(hex: $0)) }

    var body: some View {
        GeometryReader { box in
            let width = box.size.width
            switch gauge {
            case .level(let share): level(share, GColor.textSecondary, width)
            case .water(let share): level(share, Color(GSky.rain.band), width)
            case .harm(let share):
                LinearGradient(colors: Self.harm, startPoint: .leading, endPoint: .trailing).clipShape(.capsule)
                    .overlay(alignment: .leading) { knob(share, width) }
            case .daylight(let rise, let set, let now):
                HStack(spacing: 0) {
                    Color(GSky.night.band).frame(width: width * Self.share(rise))
                    Color(GSky.sun.band).frame(width: width * max(Self.share(set) - Self.share(rise), 0))
                    Color(GSky.night.band)
                }
                .clipShape(.capsule)
                .overlay(alignment: .leading) { if let now { knob(now, width) } }
            case .wind: EmptyView()
            }
        }
        .frame(height: Self.height)
        .accessibilityHidden(true)
    }

    private static func share(_ value: Double) -> Double { min(max(value, 0), 1) }

    private func level(_ share: Double, _ color: Color, _ width: Double) -> some View {
        Capsule().fill(GColor.textPrimary.opacity(0.1))
            .overlay(alignment: .leading) { Capsule().fill(color).frame(width: width * Self.share(share)) }
    }

    private func knob(_ share: Double, _ width: Double) -> some View {
        Circle().fill(.white)
            .overlay { Circle().strokeBorder(GColor.textPrimary, lineWidth: 2) }
            .frame(width: Self.knob, height: Self.knob)
            .offset(x: (width - Self.knob) * Self.share(share))
    }
}

private struct GWindCompass: View {
    let angle: Double

    var body: some View {
        Circle().fill(GColor.textPrimary.opacity(0.05))
            .overlay {
                ForEach(0..<4, id: \.self) { side in
                    Capsule().fill(GColor.textSecondary).frame(width: 1.4, height: 3).offset(y: -14.5).rotationEffect(.degrees(Double(side) * 90))
                }
            }
            .overlay {
                Path { path in
                    path.move(to: CGPoint(x: 6, y: 0))
                    for point in [CGPoint(x: 11.4, y: 17.5), CGPoint(x: 6, y: 13.8), CGPoint(x: 0.6, y: 17.5)] { path.addLine(to: point) }
                    path.closeSubpath()
                }
                .fill(GColor.textPrimary)
                .frame(width: 12, height: 20)
                .rotationEffect(.degrees(angle))
            }
            .frame(width: 38, height: 38)
            .accessibilityHidden(true)
    }
}
#endif
