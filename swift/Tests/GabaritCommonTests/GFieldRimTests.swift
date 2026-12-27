import Foundation
@testable import GabaritCommon
import Testing

struct GFieldRimTests {
    private func surfaces(_ ground: GGroundSpec, tone: GGroundTone) -> [(String, GRGBA)] {
        ground.fieldGrounds(tone: tone).flatMap { around in
            [("around", around), ("hollow", GGroundSpec.hollow(on: around, tone: tone))]
        }
    }

    @Test(arguments: GGroundValues.all)
    func rims(_ ground: GGroundSpec) throws {
        let tone = try #require(ground.tone())
        let ring = ground.focusRing(under: tone)
        for (side, colour) in surfaces(ground, tone: tone) {
            #expect(GLuminance.contrast(tone.ink, colour) >= GGlassValues.edgeMinimum, "ink against the \(side), \(ground.name)")
            let value = GLuminance.contrast(ring, colour)
            #expect(value >= GGlassValues.edgeMinimum, "focus ring against the \(side), \(ground.name): \(String(format: "%.2f", value))")
        }
    }

    @Test(arguments: [GGroundValues.light, GGroundValues.black, GGroundValues.dore])
    func theRingIsTheAccentWhereItStandsOut(_ ground: GGroundSpec) throws {
        let accent = ground.accent ?? (ground.mode == .light ? GColorValues.accent.light : GColorValues.accent.dark)
        #expect(try ground.focusRing(under: #require(ground.tone())) == accent)
    }

    @Test(arguments: GGroundValues.all.filter { $0.mode == .light })
    func aNestedControlsBottomEdgeStandsOut(_ ground: GGroundSpec) throws {
        let tone = try #require(ground.tone())
        for around in ground.fieldGrounds(tone: tone) {
            let value = GLuminance.contrast(GLuminance.laid(tone.ink, 0.2, on: around), around)
            #expect(value >= 1.3, "\(ground.name): \(String(format: "%.2f", value))")
        }
    }
}
