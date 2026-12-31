#if canImport(SwiftUI)
import GabaritCommon
import SwiftUI

/// A day on one card: its parts side by side, then the hours of the chosen one.
public struct GDayForecast: View {
    /// A part of the day: its temperature, its weather, and its sky hour after hour.
    public struct Moment {
        let name: String
        let value: String
        let symbol: String
        let sky: [String]

        public init(_ name: String, value: String, symbol: String, sky: [String]) {
            self.name = name
            self.value = value
            self.symbol = symbol
            self.sky = sky
        }
    }

    public struct Hour {
        let name: String
        let symbol: String
        let value: String
        let chance: Double
        let rain: String
        let current: Bool

        /// `chance`: of rain, from 0 to 1; the hour fills with it. `rain`: the same in words, empty when there is nothing to say.
        public init(_ name: String, symbol: String, value: String, chance: Double = 0, rain: String = "", current: Bool = false) {
            self.name = name
            self.symbol = symbol
            self.value = value
            self.chance = min(max(chance, 0), 1)
            self.rain = rain
            self.current = current
        }
    }

    let moments: [Moment]
    @Binding var chosen: Int
    let note: String
    let hours: [Hour]
    @Environment(\.horizontalSizeClass) private var width
    @Environment(\.dynamicTypeSize) private var type
    @ScaledMetric(relativeTo: .subheadline) private var scale: Double = 1

    public init(_ moments: [Moment], chosen: Binding<Int>, note: String, hours: [Hour]) {
        self.moments = moments
        _chosen = chosen
        self.note = note
        self.hours = hours
    }

    public var body: some View {
        let sizes = GWeatherSizes.of(width), large = width == .regular
        VStack(alignment: .leading, spacing: large ? 14 : 12) {
            // Large letters go on two rows.
            let columns = type > .xxLarge ? 2 : max(moments.count, 1)
            LazyVGrid(columns: Array(repeating: GridItem(.flexible(), spacing: 4), count: columns), spacing: 4) {
                ForEach(moments.indices, id: \.self) { tile($0, sizes, large) }
            }
            VStack(alignment: .leading, spacing: 10) {
                Text(note).font(Font(GTextStyles.headline, size: sizes.name)).foregroundStyle(GColor.textPrimary)
                ViewThatFits(in: .horizontal) {
                    row(sizes, large)
                    ScrollView(.horizontal) { row(sizes, large) }.scrollIndicators(.hidden)
                }
            }
            .padding(.horizontal, large ? 12 : 8)
            .padding(.bottom, 6)
        }
        .padding(large ? 8 : 6)
        .gContentCard()
    }

    private func tile(_ index: Int, _ sizes: GWeatherSizes, _ large: Bool) -> some View {
        let moment = moments[index], isChosen = index == chosen
        let shape = RoundedRectangle(cornerRadius: GRadius.md, style: .continuous)
        return Button { chosen = index } label: {
            VStack(alignment: .leading, spacing: large ? 8 : 6) {
                Text(moment.name).font(Font(GTextStyles.subheadline, size: sizes.detail).weight(isChosen ? .semibold : .regular))
                    .foregroundStyle(isChosen ? GColor.textPrimary : GColor.textSecondary)
                HStack(spacing: large ? 10 : 5) {
                    Text(moment.value).font(Font(GTextStyles.display, size: sizes.moment)).foregroundStyle(GColor.textPrimary).layoutPriority(1)
                    GWeatherSymbol(moment.symbol).font(.system(size: sizes.momentSymbol * scale)).frame(height: sizes.momentSymbol * scale * 1.3)
                }
                GSkyRibbon(moment.sky, height: large ? 12 : 9)
            }
            .lineLimit(1)
            .minimumScaleFactor(0.75)
            .padding(.horizontal, large ? 12 : 7)
            .padding(.vertical, 9)
            .frame(maxWidth: .infinity, alignment: .leading)
            .background(GColor.textPrimary.opacity(isChosen ? 0.07 : 0), in: shape)
            .contentShape(shape)
        }
        .buttonStyle(GPressStyle())
        .accessibilityElement(children: .ignore)
        .accessibilityLabel("\(moment.name), \(moment.value)")
        .accessibilityAddTraits(isChosen ? [.isButton, .isSelected] : .isButton)
    }

    private func row(_ sizes: GWeatherSizes, _ large: Bool) -> some View {
        let wet = hours.contains { !$0.rain.isEmpty }
        return HStack(spacing: large ? 8 : 4) {
            ForEach(hours.indices, id: \.self) { index in
                let hour = hours[index]
                VStack(spacing: 4) {
                    Text(hour.name).font(Font(GTextStyles.subheadline, size: sizes.detail).weight(hour.current ? .semibold : .regular))
                        .foregroundStyle(hour.current ? GColor.accentText : GColor.textSecondary)
                    GWeatherSymbol(hour.symbol).font(.system(size: sizes.hourSymbol * scale)).frame(height: sizes.hourSymbol * scale * 1.3)
                    Text(hour.value).font(Font(GTextStyles.title3, size: sizes.hour)).foregroundStyle(GColor.textPrimary)
                    if wet {
                        Text(hour.rain.isEmpty ? " " : hour.rain).font(Font(GTextStyles.footnote, size: sizes.small).weight(.semibold))
                            .foregroundStyle(Color(GWeatherTone.rainText))
                    }
                }
                .fixedSize()
                .padding(.horizontal, 3)
                .padding(.vertical, 8)
                .frame(maxWidth: .infinity)
                .background { water(hour.chance) }
                .accessibilityElement(children: .combine)
            }
        }
    }

    private func water(_ chance: Double) -> some View {
        GColor.textPrimary.opacity(0.04)
            .overlay {
                GeometryReader { box in
                    Color(GSky.rain.band).opacity(0.26)
                        .frame(height: box.size.height * chance)
                        .frame(maxHeight: .infinity, alignment: .bottom)
                }
            }
            .clipShape(.rect(cornerRadius: GRadius.md, style: .continuous))
    }
}
#endif
