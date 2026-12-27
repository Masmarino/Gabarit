import Foundation

/// WCAG 2.2 relative luminance and contrast.
package enum GLuminance {
    package static func of(_ c: GRGBA) -> Double {
        func channel(_ v: Double) -> Double { v <= 0.04045 ? v / 12.92 : pow((v + 0.055) / 1.055, 2.4) }
        return 0.2126 * channel(c.red) + 0.7152 * channel(c.green) + 0.0722 * channel(c.blue)
    }

    package static func contrast(_ a: GRGBA, _ b: GRGBA) -> Double {
        let (la, lb) = (of(a), of(b))
        return (max(la, lb) + 0.05) / (min(la, lb) + 0.05)
    }

    package static func laid(_ top: GRGBA, _ opacity: Double, on under: GRGBA) -> GRGBA {
        GRGBA(red: top.red * opacity + under.red * (1 - opacity), green: top.green * opacity + under.green * (1 - opacity),
              blue: top.blue * opacity + under.blue * (1 - opacity), alpha: 1)
    }
}

extension GRGBA {
    package func mixed(with other: GRGBA, _ amount: Double) -> GRGBA {
        GRGBA(red: red + (other.red - red) * amount, green: green + (other.green - green) * amount,
              blue: blue + (other.blue - blue) * amount, alpha: 1)
    }

    var byteRounded: GRGBA {
        func byte(_ v: Double) -> Double { (v * 255).rounded(.toNearestOrEven) / 255 }
        return GRGBA(red: byte(red), green: byte(green), blue: byte(blue), alpha: alpha)
    }
}
