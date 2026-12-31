/// The sky of a weather symbol, by its name (`cloud.rain.fill`): one colour each, the same everywhere.
public enum GSky: Sendable, CaseIterable {
    case sun, bright, cloud, fog, rain, snow, storm, night

    public init(symbol: String) {
        let has = { (part: String) in symbol.contains(part) }
        self = if has("bolt") { .storm }
            else if has("snow") { .snow }
            else if has("rain") || has("drizzle") { .rain }
            else if has("fog") { .fog }
            else if has("moon") { .night }
            else if has("cloud.sun") { .bright }
            else if has("sun") { .sun }
            else { .cloud }
    }

    /// A segment of a ribbon.
    public var band: GColorPair {
        switch self {
        case .sun: Self.pair(0xF8BB3D, 0xE0A22C)
        case .bright: Self.pair(0xF4D382, 0xA98A3C)
        case .cloud: Self.pair(0xB7C3D3, 0x5A6578)
        case .fog: Self.pair(0xCBD1DA, 0x6A717E)
        case .rain: Self.pair(0x5D9FE6, 0x4A8BD4)
        case .snow: Self.pair(0xA5D2F5, 0x7FB4DE)
        case .storm: Self.pair(0x7A6FD0, 0x6F63C4)
        case .night: Self.pair(0x8088CC, 0x4D5390)
        }
    }

    /// The top of a page, that ink stays readable on.
    public var wash: GColorPair {
        switch self {
        case .sun: Self.pair(0xFFD98A, 0x5A4212)
        case .bright: Self.pair(0xFBE6B4, 0x453A20)
        case .cloud, .fog: Self.pair(0xC3D0E2, 0x2C3646)
        case .rain: Self.pair(0x9FC4EE, 0x173A63)
        case .snow: Self.pair(0xC4E1F8, 0x24405A)
        case .storm: Self.pair(0xC6C0EC, 0x322B5C)
        case .night: Self.pair(0xCBCDF0, 0x272A54)
        }
    }

    private static func pair(_ light: UInt32, _ dark: UInt32) -> GColorPair { GColorPair(light: GRGBA(hex: light), dark: GRGBA(hex: dark)) }
}
