#if canImport(SwiftUI)
import SwiftUI

public struct GDot: View {
    let color: AnyShapeStyle
    let size: CGFloat
    let rim: Color?
    let rimWidth: CGFloat

    public init(_ color: some ShapeStyle, size: CGFloat = 8, rim: Color? = nil, rimWidth: CGFloat = 2) {
        self.color = AnyShapeStyle(color)
        self.size = size
        self.rim = rim
        self.rimWidth = rimWidth
    }

    public var body: some View {
        Circle().fill(color)
            .frame(width: size, height: size)
            .overlay { if let rim { Circle().strokeBorder(rim, lineWidth: rimWidth) } }
    }
}

public enum GPresence: Hashable, Sendable {
    case online, away, busy, offline

    public var color: Color {
        switch self {
        case .online: GColor.success
        case .away: GColor.warning
        case .busy: GColor.error
        case .offline: GColor.textDiscret
        }
    }
}

struct GPresenceDot: View {
    let presence: GPresence
    let photoSize: CGFloat
    let rim: Color
    let description: String

    init(_ presence: GPresence, photoSize: CGFloat, rim: Color = GColor.surface, description: String) {
        self.presence = presence
        self.photoSize = photoSize
        self.rim = rim
        self.description = description
    }

    var body: some View {
        let side = max(9, photoSize * 0.3)
        GDot(presence.color, size: side, rim: rim, rimWidth: max(1.5, side * 0.2))
            .offset(x: side * 0.12, y: side * 0.12)
            .accessibilityLabel(description)
            .animation(.easeInOut(duration: 0.25), value: presence)
    }
}

public extension View {
    func gPresence(_ presence: GPresence?, photoSize: CGFloat, rim: Color = GColor.surface, description: String) -> some View {
        overlay(alignment: .bottomTrailing) {
            if let presence {
                GPresenceDot(presence, photoSize: photoSize, rim: rim, description: description)
                    .transition(.scale.combined(with: .opacity))
            }
        }
        .animation(.easeInOut(duration: 0.25), value: presence)
    }
}

public struct GLitDot: View {
    let color: Color
    let size: CGFloat

    public init(_ color: Color, size: CGFloat = 6) {
        self.color = color
        self.size = size
    }

    public var body: some View {
        GDot(color, size: size).shadow(color: color, radius: 3)
    }
}
#endif
