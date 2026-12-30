#if canImport(SwiftUI)
import GabaritCommon
import SwiftUI

enum GWeatherInk {
    static let rain = Color(red: 0x25 / 255, green: 0x7D / 255, blue: 0xE0 / 255)
    static let rainOnDark = Color(red: 0x5D / 255, green: 0xB1 / 255, blue: 1)
    static let sun = Color(red: 0xE0 / 255, green: 0xA8 / 255, blue: 0)
    static let sunOnDark = Color(red: 0xF6 / 255, green: 0xD3 / 255, blue: 0x4A / 255)
}

/// The colour of a temperature in degrees Celsius, always the same: a warm day looks warm next to any other.
public enum GTemperature {
    /// On a light ground, then on a dark one: the light ones are darker, to stand out from the page.
    private static let stops: [(Double, UInt32, UInt32)] = [
        (-10, 0x7466E8, 0x9A8CFF), (0, 0x3F8FE8, 0x5AAEFF), (8, 0x22A7D6, 0x4CC9F0), (14, 0x2FAF6A, 0x5FD68B),
        (20, 0xE0A800, 0xF6D34A), (27, 0xF07F1A, 0xFF9F38), (35, 0xE5423A, 0xFF5A4F),
    ]

    public static func color(_ celsius: Double, dark: Bool) -> Color {
        func hex(_ at: Int) -> UInt32 { dark ? stops[at].2 : stops[at].1 }
        func parts(_ at: Int) -> [Double] { [16, 8, 0].map { Double((hex(at) >> $0) & 0xFF) / 255 } }
        let above = stops.firstIndex { $0.0 >= celsius } ?? stops.count - 1
        guard above > 0, celsius < stops[above].0 else {
            let c = parts(above)
            return Color(red: c[0], green: c[1], blue: c[2])
        }
        let share = (celsius - stops[above - 1].0) / (stops[above].0 - stops[above - 1].0)
        let mixed = zip(parts(above - 1), parts(above)).map { $0 + ($1 - $0) * share }
        return Color(red: mixed[0], green: mixed[1], blue: mixed[2])
    }
}
#endif
