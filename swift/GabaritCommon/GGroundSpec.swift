public enum GGroundMode: String, Sendable, Hashable {
    case light, dark
}

public struct GGroundLight: Sendable, Hashable {
    public let color: GRGBA
    public let x: Double, y: Double, radius: Double, strength: Double

    public init(color: GRGBA, x: Double, y: Double, radius: Double, strength: Double) {
        (self.color, self.x, self.y, self.radius, self.strength) = (color, x, y, radius, strength)
    }
}

public struct GGroundSpec: Sendable, Hashable {
    public let name: String
    public let mode: GGroundMode
    public let kind: GGlassKind
    public let angle: Double
    public let stops: [GRGBA]
    public let light: GGroundLight
    public let glass: GRGBA
    public let ink: GRGBA?
    public let shade: GRGBA?
    public let accent: GRGBA?

    public init(name: String, mode: GGroundMode, kind: GGlassKind, angle: Double, stops: [GRGBA], light: GGroundLight,
                glass: GRGBA, ink: GRGBA? = nil, shade: GRGBA? = nil, accent: GRGBA? = nil) {
        precondition((1...4).contains(stops.count), "a ground has 1 to 4 stops")
        (self.name, self.mode, self.kind, self.angle, self.stops) = (name, mode, kind, angle, stops)
        (self.light, self.glass, self.ink, self.shade, self.accent) = (light, glass, ink, shade, accent)
    }

    public func withAccent(_ accent: GRGBA?) -> GGroundSpec {
        GGroundSpec(name: name, mode: mode, kind: kind, angle: angle, stops: stops, light: light, glass: glass, ink: ink,
                    shade: shade, accent: accent)
    }

    public static func plain(_ color: GRGBA, mode: GGroundMode, kind: GGlassKind, glass: GRGBA,
                             accent: GRGBA? = nil) -> GGroundSpec {
        GGroundSpec(name: "plain", mode: mode, kind: kind, angle: 180, stops: [color, color],
                    light: GGroundLight(color: color, x: 0.5, y: 0, radius: 1, strength: 0), glass: glass, accent: accent)
    }
}

public extension GGroundSpec {
    private static let ambienceName = "ambience"

    static func ambience(_ colors: [GRGBA], dark: Bool, accent: GRGBA? = nil) -> GGroundSpec? {
        guard let first = colors.first else { return nil }
        let spec = GGroundSpec(name: ambienceName, mode: dark ? .dark : .light, kind: .tinted, angle: 135, stops: Array(colors.prefix(4)),
                               light: GGroundLight(color: first, x: 0.12, y: 0.04, radius: 0.6, strength: 0.4),
                               glass: GRGBA(hex: dark ? 0x161C24 : 0xFFFFFF))
        return accent.map { spec.withAccent($0) } ?? spec
    }

    /// The colours at the four corners of an ambience's mesh; a gradient ground has none.
    var corners: [GRGBA]? {
        guard name == Self.ambienceName, stops.count >= 3 else { return nil }
        if stops.count > 3 { return Array(stops.prefix(4)) }
        let (b, c) = (stops[1], stops[2])
        func at(_ x: Double, _ y: Double) -> Double { x + (y - x) * 0.35 }
        return stops + [GRGBA(red: at(c.red, b.red), green: at(c.green, b.green), blue: at(c.blue, b.blue), alpha: 1)]
    }
}
