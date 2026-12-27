#if canImport(SwiftUI)
import SwiftUI

public struct GRowGround: View {
    let isSelected: Bool
    let isPressed: Bool
    let isHovered: Bool
    let onGlass: Bool
    let radius: CGFloat
    let hover: Color
    @Environment(\.colorScheme) private var scheme

    public init(isSelected: Bool, isPressed: Bool = false, isHovered: Bool = false, onGlass: Bool = false, radius: CGFloat = GRadius.md,
                hover: Color = GColor.hover) {
        self.isSelected = isSelected
        self.isPressed = isPressed
        self.isHovered = isHovered
        self.onGlass = onGlass
        self.radius = radius
        self.hover = hover
    }

    public var body: some View {
        RoundedRectangle(cornerRadius: radius, style: .continuous)
            .fill(color)
            .shadow(color: isSelected && onGlass && scheme == .dark ? Color.black.opacity(0.08) : .clear, radius: 4, y: 2)
    }

    private var color: Color {
        if isSelected { return onGlass ? (scheme == .dark ? .white.opacity(0.16) : GColor.hover) : GSidebarRow.selectedFill }
        if isPressed { return GColor.hover }
        if isHovered { return onGlass ? (scheme == .dark ? .white.opacity(0.08) : GColor.rowHover) : hover }
        return .clear
    }
}

public struct GConversationRowStyle: ButtonStyle {
    let isSelected: Bool
    let onGlass: Bool

    public init(isSelected: Bool = false, onGlass: Bool = false) {
        self.isSelected = isSelected
        self.onGlass = onGlass
    }

    public func makeBody(configuration: Configuration) -> some View {
        Face(label: configuration.label, isPressed: configuration.isPressed, isSelected: isSelected, onGlass: onGlass)
    }

    private struct Face<Label: View>: View {
        let label: Label
        let isPressed: Bool
        let isSelected: Bool
        let onGlass: Bool
        @State private var hovering = false

        var body: some View {
            label
                .background { GRowGround(isSelected: isSelected, isPressed: isPressed, isHovered: hovering, onGlass: onGlass) }
                .onHover { hovering = $0 }
                .animation(.easeOut(duration: 0.12), value: hovering)
                .animation(.easeOut(duration: 0.15), value: isPressed)
        }
    }
}
#endif
