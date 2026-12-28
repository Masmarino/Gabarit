package enum GAccentRule {
    static let amounts = (0...20).map { min(Double($0) * 0.05, 1) }
    package static func selected(_ mode: GGroundMode) -> Double { mode == .light ? 0.1 : 0.16 }
    static let inks = [GRGBA(hex: 0xFFFFFF), GPaletteValues.slate900]
}

extension GGroundSpec {
    func accentSurfaces(veil: Double) -> [GRGBA] {
        let (kind, card) = (kind.values, cardFill)
        return worstPoints.flatMap { point -> [GRGBA] in
            let veiled = GLuminance.laid(glass, veil, on: point)
            return [veiled] + [kind.thin, kind.regular, kind.thick].map { GLuminance.laid(glass, $0, on: veiled) }
                + [GLuminance.laid(card, card.alpha, on: veiled)]
        }
    }

    func accentFills(_ accent: GRGBA, veil: Double) -> [GRGBA] {
        [accent] + worstPoints.map {
            GLuminance.laid(accent, GGlassValues.controlProminent, on: GLuminance.laid(glass, veil, on: $0))
        }
    }

    public func accentTone() -> GAccentTone? {
        guard accent != nil, let tone = tone() else { return nil }
        return accentTone(under: tone)
    }

    package func accentTone(under tone: GGroundTone) -> GAccentTone? {
        guard let accent = accent?.opacity(1) else { return nil }
        let surfaces = accentSurfaces(veil: tone.veil)
        let text = GAccentRule.amounts.lazy.map { accent.mixed(with: tone.ink, $0) }.first { candidate in
            surfaces.allSatisfy { GLuminance.contrast(candidate, $0) >= GGlassValues.textMinimum - 1e-9 }
        } ?? tone.ink
        let fills = accentFills(accent, veil: tone.veil)
        func worst(_ ink: GRGBA) -> Double { fills.map { GLuminance.contrast(ink, $0) }.min() ?? 0 }
        var on = GAccentRule.inks[0]
        for ink in GAccentRule.inks.dropFirst() where worst(ink) > worst(on) { on = ink }
        return GAccentTone(accent: accent, accentText: text.byteRounded, onAccent: on,
                           selected: GAccentRule.selected(mode))
    }

    func accentEdge(under tone: GGroundTone) -> Double? {
        guard let accent else { return nil }
        return worstPoints.map { GLuminance.contrast(accent, GLuminance.laid(glass, tone.veil, on: $0)) }.min()
    }

    func onAccentContrast(_ accentTone: GAccentTone, under tone: GGroundTone) -> Double {
        accentFills(accentTone.accent, veil: tone.veil).map { GLuminance.contrast(accentTone.onAccent, $0) }.min() ?? 0
    }
}
