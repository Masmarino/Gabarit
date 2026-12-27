#if canImport(SwiftUI)
import SwiftUI

public struct GProgressRing<Center: View>: View {
    let value: Double?
    let size: CGFloat
    let lineWidth: CGFloat
    let style: AnyShapeStyle
    let track: Color
    let glow: (color: Color, radius: CGFloat)?
    let animation: Animation?
    let center: Center

    public init(value: Double?, size: CGFloat, lineWidth: CGFloat, style: some ShapeStyle, track: Color,
                glow: (color: Color, radius: CGFloat)? = nil, animation: Animation? = nil, @ViewBuilder center: () -> Center) {
        self.value = value
        self.size = size
        self.lineWidth = lineWidth
        self.style = AnyShapeStyle(style)
        self.track = track
        self.glow = glow
        self.animation = animation
        self.center = center()
    }

    public var body: some View {
        ZStack {
            Circle().stroke(track, lineWidth: lineWidth)
            if let value { filled(value) }
            center
        }
        .frame(width: size, height: size)
    }

    @ViewBuilder private func filled(_ value: Double) -> some View {
        let arc = Circle().trim(from: 0, to: value)
            .stroke(style, style: StrokeStyle(lineWidth: lineWidth, lineCap: .round))
            .rotationEffect(.degrees(-90))
        let lit = arc.shadow(color: glow?.color ?? .clear, radius: glow?.radius ?? 0)
        if let animation { lit.animation(animation, value: value) } else { lit }
    }
}
#endif
