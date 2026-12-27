#if canImport(SwiftUI)
import Synchronization
import SwiftUI

extension EnvironmentValues {
    @Entry var gThemeAccent: GRGBA?

    private var accentedGround: GGroundSpec {
        gResolvedGround.withAccent(gResolvedGround.accent ?? gThemeAccent ?? GTheme.current.accent)
    }

    var gAccentTone: GAccentTone? { GAccentToneCache.tone(of: accentedGround) }

    var gFocusRing: Color { Color(GFocusRingCache.ring(on: accentedGround)) }
}

enum GAccentToneCache {
    private static let known: [GGroundSpec: GAccentTone] = [GGroundValues.dore: GAccentTones.dore]
    private static let computed = Mutex<[GGroundSpec: GAccentTone]>([:])

    static func tone(of spec: GGroundSpec) -> GAccentTone? {
        guard spec.accent != nil else { return nil }
        if let tone = known[spec] { return tone }
        return computed.withLock { cache in
            if let tone = cache[spec] { return tone }
            let tone = spec.accentTone(under: GGroundToneCache.tone(of: spec))
            cache[spec] = tone
            return tone
        }
    }
}

enum GFocusRingCache {
    private static let computed = Mutex<[GGroundSpec: GRGBA]>([:])

    static func ring(on spec: GGroundSpec) -> GRGBA {
        computed.withLock { cache in
            if let ring = cache[spec] { return ring }
            let ring = spec.focusRing(under: GGroundToneCache.tone(of: spec))
            cache[spec] = ring
            return ring
        }
    }
}

@Observable
final class GThemeAccent: @unchecked Sendable {
    static let shared = GThemeAccent()
    var accent: GRGBA?
}

public extension GTheme {
    var accent: GRGBA? {
        get { GThemeAccent.shared.accent }
        set { GThemeAccent.shared.accent = newValue }
    }
}

public struct GAccentStyle: ShapeStyle {
    public enum Role: Sendable, Hashable {
        case accent
        case text
        case onAccent
        case selectedFill
    }

    let role: Role

    public init(_ role: Role) { self.role = role }

    public func resolve(in environment: EnvironmentValues) -> Color.Resolved {
        Self.color(role, environment.gAccentTone).resolve(in: environment)
    }

    static func color(_ role: Role, _ tone: GAccentTone?) -> Color {
        guard let tone else {
            return switch role {
            case .accent: GColor.accent
            case .text: GColor.accentText
            case .onAccent: GColor.onPrimary
            case .selectedFill: GColor.selectedFill
            }
        }
        return switch role {
        case .accent: Color(tone.accent)
        case .text: Color(tone.accentText)
        case .onAccent: Color(tone.onAccent)
        case .selectedFill: Color(tone.accent.opacity(tone.selected))
        }
    }
}

public extension ShapeStyle where Self == GAccentStyle {
    static var gAccent: GAccentStyle { GAccentStyle(.accent) }
    static var gAccentText: GAccentStyle { GAccentStyle(.text) }
    static var gOnAccent: GAccentStyle { GAccentStyle(.onAccent) }
}

/// The accent, or its first step toward the ink that stands out around a field.
struct GFocusRing: ShapeStyle {
    func resolve(in environment: EnvironmentValues) -> Color.Resolved { environment.gFocusRing.resolve(in: environment) }
}

extension ShapeStyle where Self == GFocusRing {
    static var gFocusRing: GFocusRing { GFocusRing() }
}
#endif
