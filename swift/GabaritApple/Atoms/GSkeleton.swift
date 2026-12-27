#if canImport(SwiftUI)
import SwiftUI

public struct GSkeleton: View {
    var height: CGFloat
    var cornerRadius: CGFloat
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    private static let shimmer: TimeInterval = 1.4

    public init(height: CGFloat = 20, cornerRadius: CGFloat = GRadius.md) {
        self.height = height
        self.cornerRadius = cornerRadius
    }

    public var body: some View {
        let shape = RoundedRectangle(cornerRadius: cornerRadius, style: .continuous)
        shape
            .fill(GColor.textPrimary.opacity(0.09))
            .overlay {
                if !reduceMotion {
                    // At the screen's own rate, a page of skeletons keeps the processor busy.
                    TimelineView(.animation(minimumInterval: 1 / 30)) { timeline in
                        GeometryReader { geometry in
                            LinearGradient(colors: [.clear, Color.white.opacity(0.22), .clear], startPoint: .leading, endPoint: .trailing)
                                .frame(width: geometry.size.width * 0.6)
                                .offset(x: Self.phase(at: timeline.date) * geometry.size.width * 1.4)
                        }
                    }
                }
            }
            .clipShape(shape)
            .frame(height: height)
            .accessibilityHidden(true)
    }

    private static func phase(at date: Date) -> CGFloat {
        let t = date.timeIntervalSinceReferenceDate.truncatingRemainder(dividingBy: shimmer) / shimmer
        return CGFloat(1 - 2 * t)
    }
}

public struct GPlaceholder<Content: View>: View {
    let ground: Color
    let radius: CGFloat
    let content: Content

    public init(_ ground: Color = GColor.track, radius: CGFloat = GRadius.md, @ViewBuilder content: () -> Content) {
        self.ground = ground
        self.radius = radius
        self.content = content()
    }

    public var body: some View {
        RoundedRectangle(cornerRadius: radius, style: .continuous).fill(ground).overlay { content }
    }
}

public struct GCanvas<Content: View>: View {
    let ground: Color
    let radius: CGFloat
    let content: Content

    public init(_ ground: Color, radius: CGFloat = GRadius.lg, @ViewBuilder content: () -> Content) {
        self.ground = ground
        self.radius = radius
        self.content = content()
    }

    public var body: some View {
        ZStack {
            RoundedRectangle(cornerRadius: radius, style: .continuous).fill(ground)
            content
        }
    }
}

public struct GBannerPlaceholder: View {
    public init() {}

    public var body: some View {
        LinearGradient.gDiagonal(GColor.accent.opacity(0.55), GPalette.indigo600.opacity(0.45))
            .overlay { Image(systemName: "photo").font(.system(size: 22)).foregroundStyle(.white.opacity(0.7)) }
    }
}
#endif
