#if canImport(SwiftUI)
import SwiftUI

public struct GTooltip: View {
    let title: String

    public init(_ title: String) { self.title = title }

    public var body: some View {
        HStack(spacing: 0) {
            Point().fill(GColor.surface).frame(width: 6, height: 12)
            Text(title)
                .font(GFont.callout.weight(.semibold))
                .foregroundStyle(.gInk)
                .lineLimit(1)
                .padding(.horizontal, 12).padding(.vertical, 8)
                .gCardDepth(RoundedRectangle(cornerRadius: GRadius.md, style: .continuous), fill: GColor.surfaceOpaque)
        }
        .compositingGroup()
        .shadow(color: .black.opacity(0.18), radius: 8, y: 2)
        .fixedSize()
        .allowsHitTesting(false)
        .accessibilityHidden(true)
    }

    private struct Point: Shape {
        func path(in rect: CGRect) -> Path {
            Path { path in
                path.move(to: CGPoint(x: rect.maxX, y: rect.minY))
                path.addLine(to: CGPoint(x: rect.minX, y: rect.midY))
                path.addLine(to: CGPoint(x: rect.maxX, y: rect.maxY))
                path.closeSubpath()
            }
        }
    }
}
#endif
