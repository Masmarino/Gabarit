#if canImport(SwiftUI)
import SwiftUI

/// The sizes of the weather page, tighter on a phone than on a large iPad. Every one follows the text size of the system.
struct GWeatherSizes {
    let name: Double
    let detail: Double
    let small: Double
    let temperature: Double
    let sentence: Double
    let sky: Double
    let moment: Double
    let momentSymbol: Double
    let hour: Double
    let hourSymbol: Double
    let high: Double
    let low: Double
    let rowSymbol: Double
    let figure: Double

    static let phone = GWeatherSizes(name: 14, detail: 12, small: 11, temperature: 54, sentence: 17, sky: 96, moment: 18, momentSymbol: 17,
                                     hour: 14, hourSymbol: 17, high: 16, low: 14, rowSymbol: 20, figure: 17)
    static let large = GWeatherSizes(name: 17, detail: 14, small: 13, temperature: 82, sentence: 25, sky: 124, moment: 26, momentSymbol: 24,
                                     hour: 17, hourSymbol: 21, high: 19, low: 17, rowSymbol: 24, figure: 20)

    static func of(_ width: UserInterfaceSizeClass?) -> GWeatherSizes { width == .regular ? .large : .phone }
}
#endif
