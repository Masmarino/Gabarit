#if canImport(SwiftUI)
import SwiftUI

public struct GGridCard<Content: View>: View {
    let isSelected: Bool
    let content: Content
    @State private var hovering = false

    public init(isSelected: Bool = false, @ViewBuilder content: () -> Content) {
        self.isSelected = isSelected
        self.content = content()
    }

    public var body: some View {
        let shape = RoundedRectangle(cornerRadius: GRadius.lg, style: .continuous)
        content
            .frame(maxWidth: .infinity)
            .padding(.vertical, 12).padding(.horizontal, 8)
            .gCardDepth(shape)
            .overlay { if hovering { shape.fill(GColor.hover) } }
            .overlay { shape.strokeBorder(isSelected ? GColor.accent : GColor.hairline, lineWidth: isSelected ? 1.5 : 1) }
            .contentShape(shape)
            .onHover { hovering = $0 }
    }
}

public struct GListRowStyle: ButtonStyle {
    public init() {}

    public func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .contentShape(Rectangle())
            .modifier(GRowHover())
            .opacity(configuration.isPressed ? 0.6 : 1)
    }
}
#endif
