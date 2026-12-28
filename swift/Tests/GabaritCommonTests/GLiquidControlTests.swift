import Foundation
import GabaritCommon
import Testing

struct GLiquidControlTests {
    static func under(_ tint: GRGBA, on point: GRGBA, tone: GGroundTone, pressed: Bool) -> GRGBA {
        let glass = GLuminance.laid(GRGBA(hex: 0xFFFFFF), tone.liquid * 0.5, on: point)
        let tinted = GLuminance.laid(tint, GGlassValues.controlProminent, on: glass)
        return pressed ? GLuminance.laid(GRGBA(hex: 0xFFFFFF), GGlassValues.controlPressLight, on: tinted) : tinted
    }

    @Test(arguments: GGroundValues.all)
    func prominentText(_ ground: GGroundSpec) throws {
        let tone = try #require(ground.tone())
        let light = ground.mode == .light
        func pick(_ pair: GColorPair) -> GRGBA { light ? pair.light : pair.dark }
        let onPrimary = pick(GColorValues.onPrimary)
        let tints = [("ink", pick(GColorValues.primary), onPrimary),
                     ("accent", GPaletteValues.rust600, GRGBA(hex: 0xFFFFFF)),
                     ("danger", light ? GPaletteValues.red700 : GPaletteValues.red400, onPrimary)]
        for (name, tint, ink) in tints {
            for point in ground.worstPoints {
                for pressed in light ? [false] : [false, true] {
                    let value = GLuminance.contrast(ink, Self.under(tint, on: point, tone: tone, pressed: pressed))
                    #expect(value >= GGlassValues.textMinimum, "\(name) on \(ground.name)\(pressed ? ", pressed" : ""): \(value)")
                }
            }
        }
    }
}
