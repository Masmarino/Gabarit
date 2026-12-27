#if canImport(SwiftUI)
import SwiftUI

public struct GInk: ShapeStyle {
    public enum Level: Sendable { case primary, secondary, discreet }
    let level: Level

    public init(_ level: Level) { self.level = level }

    public func resolve(in environment: EnvironmentValues) -> Color.Resolved {
        let tone = environment.gGroundTone
        let more = environment.colorSchemeContrast == .increased
        let alpha = switch level {
        case .primary: 1.0
        case .secondary: more ? 1 : tone.ink2
        case .discreet: more ? tone.ink2 : tone.ink3
        }
        return Color(tone.ink.opacity(alpha)).resolve(in: environment)
    }
}

public extension ShapeStyle where Self == GInk {
    static var gInk: GInk { GInk(.primary) }
    static var gInk2: GInk { GInk(.secondary) }
    static var gInk3: GInk { GInk(.discreet) }
}
#endif
