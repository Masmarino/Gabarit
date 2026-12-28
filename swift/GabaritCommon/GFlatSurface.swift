/// The ink's opacities on the flat surfaces: panels, controls and fields.
package enum GFlatValues {
    package static let trace = 0.07
    package static let thinTrace = 0.04
    package static let tintedMix = 0.02
    package static let hollow = 0.05
    package static let control = 0.06
    package static let controlHovered = 0.10
    package static let controlPressed = 0.14
    package static let prominentHovered = 0.94
    package static let prominentPressed = 0.86

    package static func trace(_ density: GGlassDensity) -> Double { density == .thin ? thinTrace : trace }
}

extension GGroundSpec {
    /// The opaque colour under a flat surface: the glass, or a tinted ground's average seen through its veil.
    package func flatBase(tone: GGroundTone) -> GRGBA {
        guard kind == .tinted, !stops.isEmpty else { return glass.opacity(1) }
        let n = Double(stops.count), v = tone.veil
        func seen(_ average: Double, _ over: Double) -> Double { average * (1 - v) + over * v }
        return GRGBA(red: seen(stops.map(\.red).reduce(0, +) / n, glass.red), green: seen(stops.map(\.green).reduce(0, +) / n, glass.green),
                     blue: seen(stops.map(\.blue).reduce(0, +) / n, glass.blue), alpha: 1)
    }

    package func tintedSurface(tone: GGroundTone) -> GRGBA { flatBase(tone: tone).mixed(with: tone.ink, GFlatValues.tintedMix) }

    func flatPanel(_ density: GGlassDensity, on under: GRGBA, tone: GGroundTone) -> GRGBA {
        if density == .regular { return GLuminance.laid(cardFill, cardFill.alpha, on: under) }
        if kind == .tinted { return tintedSurface(tone: tone) }
        return GLuminance.laid(tone.ink, GFlatValues.trace(density), on: density == .thick ? flatBase(tone: tone) : under)
    }

    /// Every colour a field can stand on: the ground, a card, a sheet, a card in a sheet.
    func fieldGrounds(tone: GGroundTone) -> [GRGBA] {
        worstPoints.flatMap { point -> [GRGBA] in
            let ground = GLuminance.laid(glass, tone.veil, on: point)
            let sheet = GLuminance.laid(glass, kind.values.thick, on: ground)
            return [ground, sheet, flatPanel(.regular, on: ground, tone: tone), flatPanel(.regular, on: sheet, tone: tone),
                    flatPanel(.thick, on: ground, tone: tone)]
        }
    }

    static func hollow(on under: GRGBA, tone: GGroundTone) -> GRGBA { GLuminance.laid(tone.ink, GFlatValues.hollow, on: under) }

    /// The focus ring: the accent, or its first step toward the ink that stands out from a field and its surroundings.
    package func focusRing(under tone: GGroundTone) -> GRGBA {
        let accent = accent?.opacity(1) ?? (mode == .light ? GColorValues.accent.light : GColorValues.accent.dark)
        let around = fieldGrounds(tone: tone)
        let surfaces = around + around.map { Self.hollow(on: $0, tone: tone) }
        return GAccentRule.amounts.lazy.map { accent.mixed(with: tone.ink, $0) }.first { ring in
            surfaces.allSatisfy { GLuminance.contrast(ring, $0) >= GGlassValues.edgeMinimum }
        } ?? tone.ink
    }
}
