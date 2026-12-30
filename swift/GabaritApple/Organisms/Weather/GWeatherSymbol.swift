#if canImport(SwiftUI)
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
        let cloud = Color(white: scheme == .dark ? 0.86 : 0.62)
        let sun = Color(red: 1, green: 0.76, blue: 0.18), moon = Color(red: 0.56, green: 0.61, blue: 0.85)
        let rain = Color(red: 0.35, green: 0.72, blue: 1)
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
