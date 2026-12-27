#if canImport(SwiftUI)
import Synchronization
import SwiftUI

public extension EnvironmentValues {
    @Entry var gGround: GGroundSpec?

    internal var gResolvedGround: GGroundSpec { gGround ?? .plain(colorScheme) }

    var gGroundTone: GGroundTone { GGroundToneCache.tone(of: gResolvedGround) }
}

extension GGroundSpec {
    static func plain(_ scheme: ColorScheme) -> GGroundSpec { scheme == .dark ? GGroundValues.dark : GGroundValues.light }

    var colorScheme: ColorScheme { mode == .dark ? .dark : .light }
}

enum GGroundToneCache {
    private static let known: [GGroundSpec: GGroundTone] = [
        GGroundValues.light: GGroundTones.light, GGroundValues.dark: GGroundTones.dark,
        GGroundValues.black: GGroundTones.black, GGroundValues.aurore: GGroundTones.aurore,
        GGroundValues.lagune: GGroundTones.lagune, GGroundValues.braise: GGroundTones.braise,
        GGroundValues.nuitPolaire: GGroundTones.nuitPolaire, GGroundValues.sousBois: GGroundTones.sousBois,
        GGroundValues.laiton: GGroundTones.laiton, GGroundValues.givre: GGroundTones.givre,
        GGroundValues.dore: GGroundTones.dore,
    ]
    private static let computed = Mutex<[GGroundSpec: GGroundTone]>([:])

    static func tone(of spec: GGroundSpec) -> GGroundTone {
        if let tone = known[spec] { return tone }
        return computed.withLock { cache in
            if let tone = cache[spec] { return tone }
            let tone = spec.tone() ?? GGroundTone(veil: 1, ink: spec.resolvedInk, ink2: 1, ink3: 1, liquid: 0, shade: spec.resolvedShade)
            cache[spec] = tone
            return tone
        }
    }
}

/// A ground alone, for what stands outside a page.
public struct GGround: View {
    var spec: GGroundSpec?
    @Environment(\.gResolvedGround) private var current

    public init(_ spec: GGroundSpec? = nil) {
        self.spec = spec
    }

    public var body: some View {
        GGroundPaint(spec: spec ?? current)
            .ignoresSafeArea()
            .allowsHitTesting(false)
            .accessibilityHidden(true)
    }
}

struct GGroundPaint: View {
    let spec: GGroundSpec

    var body: some View {
        let tone = GGroundToneCache.tone(of: spec)
        GeometryReader { geometry in
            let size = geometry.size
            ZStack {
                if let corners = spec.corners {
                    MeshGradient(width: 2, height: 2, points: [[0, 0], [1, 0], [0, 1], [1, 1]], colors: corners.map { Color($0) },
                                 smoothsColors: false)
                } else {
                    LinearGradient(stops: stops, startPoint: line(in: size).start, endPoint: line(in: size).end)
                }
                let light = spec.light
                if light.strength > 0 {
                    RadialGradient(stops: [.init(color: Color(light.color.opacity(light.strength)), location: 0),
                                           .init(color: Color(light.color.opacity(light.strength * 0.45)), location: 0.45),
                                           .init(color: Color(light.color.opacity(0)), location: 1)],
                                   center: UnitPoint(x: light.x, y: light.y), startRadius: 0,
                                   endRadius: max(1, light.radius * max(size.width, size.height)))
                }
                if tone.veil > 0 { Color(spec.glass.opacity(tone.veil)) }
            }
        }
    }

    private var stops: [Gradient.Stop] {
        let colors = spec.stops.count == 1 ? [spec.stops[0], spec.stops[0]] : spec.stops
        return colors.enumerated().map { index, color in
            .init(color: Color(color), location: Double(index) / Double(colors.count - 1))
        }
    }

    private func line(in size: CGSize) -> (start: UnitPoint, end: UnitPoint) {
        guard size.width > 0, size.height > 0 else { return (.top, .bottom) }
        let angle = spec.angle * .pi / 180
        let (dx, dy) = (sin(angle), -cos(angle))
        let half = (abs(size.width * dx) + abs(size.height * dy)) / 2
        let (ux, uy) = (dx * half / size.width, dy * half / size.height)
        return (UnitPoint(x: 0.5 - ux, y: 0.5 - uy), UnitPoint(x: 0.5 + ux, y: 0.5 + uy))
    }
}

public extension View {
    /// Paints the page with a ground, and sets its ink, its accent and its color scheme.
    func gGround(_ spec: GGroundSpec? = nil) -> some View {
        modifier(GGroundModifier(spec: spec))
    }
}

private struct GGroundModifier: ViewModifier {
    let spec: GGroundSpec?
    @Environment(\.colorScheme) private var scheme
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    func body(content: Content) -> some View {
        let ground = spec ?? .plain(scheme)
        content
            .environment(\.gGround, ground)
            // Read here, so that a new theme accent redraws the whole page.
            .environment(\.gThemeAccent, GTheme.current.accent)
            .environment(\.gGroundPainted, true)
            .background {
                GGroundPaint(spec: ground)
                    .id(ground)
                    .transition(.opacity)
                    .ignoresSafeArea()
                    .allowsHitTesting(false)
                    .accessibilityHidden(true)
            }
            .animation(reduceMotion ? nil : GAnimation.ground, value: ground)
            .environment(\.colorScheme, ground.colorScheme)
            #if os(iOS)
            .toolbarColorScheme(ground.colorScheme, for: .navigationBar, .tabBar)
            #endif
    }
}
#endif
