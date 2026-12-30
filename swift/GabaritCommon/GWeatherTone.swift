/// What a weather symbol looks like from afar, by its name (`cloud.rain.fill`).
public enum GWeatherTone: Sendable, CaseIterable {
    case sun, cloud, rain, night

    public init(symbol: String) {
        if ["rain", "drizzle", "snow", "bolt"].contains(where: symbol.contains) {
            self = .rain
        } else if symbol.contains("moon") {
            self = .night
        } else {
            self = symbol.contains("sun") ? .sun : .cloud
        }
    }

    /// An opaque ground that ink stays readable on.
    public var ground: GColorPair {
        switch self {
        case .sun: GColorPair(light: GRGBA(hex: 0xFFF1CC), dark: GRGBA(hex: 0x3A3120))
        case .cloud: GColorPair(light: GRGBA(hex: 0xE1E6EE), dark: GRGBA(hex: 0x2F343D))
        case .rain: GColorPair(light: GRGBA(hex: 0xD3E6FB), dark: GRGBA(hex: 0x1F3550))
        case .night: GColorPair(light: GRGBA(hex: 0xE1E0F8), dark: GRGBA(hex: 0x2B2A4A))
        }
    }

    /// A chance of rain, written on a card.
    public static let rainText = GColorPair(light: GRGBA(hex: 0x14559A), dark: GRGBA(hex: 0x8CC4FF))
}
