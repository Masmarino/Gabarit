import Foundation

public struct GGroundTone: Sendable, Hashable {
    public let veil: Double
    public let ink: GRGBA
    public let ink2: Double
    public let ink3: Double
    public let liquid: Double
    public let shade: GRGBA

    public init(veil: Double, ink: GRGBA, ink2: Double, ink3: Double, liquid: Double, shade: GRGBA) {
        (self.veil, self.ink, self.ink2, self.ink3, self.liquid, self.shade) = (veil, ink, ink2, ink3, liquid, shade)
    }
}

extension GGroundSpec {
    package var resolvedInk: GRGBA { ink ?? (mode == .light ? GColorValues.textPrimary.light : GColorValues.textPrimary.dark) }

    package var resolvedShade: GRGBA {
        if let shade { return shade }
        let darkest = stops.min { GLuminance.of($0) < GLuminance.of($1) }!
        func byte(_ v: Double) -> Double { ((v * 255).rounded() * 0.3).rounded(.toNearestOrEven) / 255 }
        return GRGBA(red: byte(darkest.red), green: byte(darkest.green), blue: byte(darkest.blue), alpha: 1)
    }

    var lightStop: Int {
        let angle = angle * .pi / 180
        let (dx, dy) = (sin(angle), -cos(angle))
        let reach = (abs(dx) + abs(dy)) / 2
        let along = min(max(((light.x - 0.5) * dx + (light.y - 0.5) * dy) / reach / 2 + 0.5, 0), 1)
        return Int((along * Double(stops.count - 1)).rounded(.toNearestOrEven))
    }

    package var worstPoints: [GRGBA] {
        stops + [GLuminance.laid(light.color, light.strength, on: stops[lightStop])]
    }

    /// The veil and the ink opacities that keep every text readable at the ground's worst point.
    public func tone() -> GGroundTone? {
        let (ink, points) = (resolvedInk, worstPoints)
        func holds(_ veil: Double, _ alpha: Double, _ minimum: Double, white: Double = 0) -> Bool {
            points.allSatisfy { point in
                let under = GLuminance.laid(GRGBA(hex: 0xFFFFFF), white, on: GLuminance.laid(glass, veil, on: point))
                return GLuminance.contrast(GLuminance.laid(ink, alpha, on: under), under) >= minimum
            }
        }
        let steps = (0...100).map { Double($0) / 100 }
        let (text, edge) = (GGlassValues.textMinimum, GGlassValues.edgeMinimum)
        guard let veil = steps.first(where: {
            holds($0, 1, text) && holds($0, GGlassValues.inkSecondaryMax, text) && holds($0, GGlassValues.inkDiscretMax, edge)
        }) else { return nil }
        let ink2 = steps.first { $0 >= GGlassValues.inkSecondary - 1e-9 && holds(veil, $0, text) } ?? 1
        let ink3 = steps.first { $0 >= GGlassValues.inkDiscret - 1e-9 && holds(veil, $0, edge) } ?? 1
        let liquid = steps.reversed().first { $0 <= kind.values.liquid + 1e-9 && holds(veil, 1, text, white: $0) } ?? 0
        return GGroundTone(veil: veil, ink: ink, ink2: ink2, ink3: ink3, liquid: liquid, shade: resolvedShade)
    }
}
