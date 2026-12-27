#if canImport(SwiftUI)
import SwiftUI

public struct GDivider: View {
    let axis: Axis
    let color: AnyShapeStyle
    let thickness: CGFloat
    let length: CGFloat?

    public init(_ axis: Axis = .horizontal, color: some ShapeStyle = GColor.hairline, thickness: CGFloat = 1, length: CGFloat? = nil) {
        self.axis = axis
        self.color = AnyShapeStyle(color)
        self.thickness = thickness
        self.length = length
    }

    public var body: some View {
        Rectangle().fill(color)
            .frame(width: axis == .vertical ? thickness : length, height: axis == .vertical ? length : thickness)
            .accessibilityHidden(true)
    }
}

public struct GColorBar: View {
    let color: AnyShapeStyle
    let width: CGFloat
    let height: CGFloat?
    let radius: CGFloat?

    public init(_ color: some ShapeStyle, width: CGFloat = 3, height: CGFloat? = nil, radius: CGFloat? = nil) {
        self.color = AnyShapeStyle(color)
        self.width = width
        self.height = height
        self.radius = radius
    }

    public var body: some View {
        Group {
            if let radius { RoundedRectangle(cornerRadius: radius).fill(color) } else { GControlShape().fill(color) }
        }
        .frame(width: width, height: height)
    }
}

public enum GDropPlace: Hashable, Sendable {
    case before, after, inside
}

public struct GInsertionMark: View {
    public init() {}

    public var body: some View {
        HStack(spacing: 0) {
            Circle().strokeBorder(GColor.accent, lineWidth: 2).frame(width: 7, height: 7)
            Rectangle().fill(GColor.accent).frame(height: 2)
        }
        .padding(.horizontal, 4)
        .allowsHitTesting(false)
        .accessibilityHidden(true)
    }
}
#endif
