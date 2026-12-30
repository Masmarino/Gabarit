#if canImport(SwiftUI)
import GabaritCommon
import SwiftUI

/// A weather symbol in its colours, with clouds that stay visible on a light ground.
public struct GWeatherSymbol: View {
    let name: String
    @Environment(\.colorScheme) private var scheme

    public init(_ name: String) { self.name = name }

    public var body: some View {
        let colors = colors
        Image(systemName: name)
            .symbolRenderingMode(.palette)
            .foregroundStyle(colors[0], colors.count > 1 ? colors[1] : colors[0], colors[colors.count - 1])
    }

    private var colors: [Color] {
        let dark = scheme == .dark
        let cloud = Color(GRGBA(hex: dark ? 0xA3AFC0 : 0x8B97A8)), rain = Color(GRGBA(hex: dark ? 0x5DB1FF : 0x3B8EE0))
        let sun = Color(GRGBA(hex: 0xF5A623)), moon = Color(GRGBA(hex: 0x8F9BE0))
        return switch name {
        case "sun.max.fill": [sun]
        case "moon.stars.fill": [moon, sun]
        case "cloud.sun.fill": [cloud, sun]
        case "cloud.moon.fill": [cloud, moon]
        case "cloud.rain.fill", "cloud.drizzle.fill", "cloud.snow.fill": [cloud, rain]
        case "cloud.bolt.rain.fill": [cloud, sun, rain]
        default: [cloud, cloud]
        }
    }
}
#endif
