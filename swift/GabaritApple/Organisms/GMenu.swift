#if canImport(SwiftUI)
import SwiftUI

public struct GMenuItem: View {
    let title: String
    let systemImage: String
    var role: ButtonRole?
    var checked: Bool?
    let action: () -> Void

    public init(title: String, systemImage: String, role: ButtonRole? = nil, checked: Bool? = nil, action: @escaping () -> Void) {
        self.title = title
        self.systemImage = systemImage
        self.role = role
        self.checked = checked
        self.action = action
    }

    public var body: some View {
        Button(role: role, action: action) {
            GLive { hovering, pressed in row.background(pressed ? GColor.press : hovering ? GColor.hover : Color.clear) }
        }
        .buttonStyle(GLiveStyle())
        .gDimmedWhenDisabled()
        .accessibilityAddTraits(checked == true ? .isSelected : [])
    }

    private var row: some View {
        HStack(spacing: 10) {
            Image(systemName: systemImage).font(GFont.subheadline).frame(width: 20).accessibilityHidden(true)
            Text(title).font(GFont.body)
            Spacer(minLength: 12)
            if let checked {
                Image(systemName: "checkmark")
                    .font(GFont.subheadline.weight(.semibold))
                    .foregroundStyle(.gAccent)
                    .frame(width: 16)
                    // Always drawn: the menu keeps its width when the choice changes.
                    .opacity(checked ? 1 : 0)
                    .accessibilityHidden(true)
            }
        }
        .foregroundStyle(role == .destructive ? AnyShapeStyle(GDestructiveInk()) : AnyShapeStyle(.gInk))
        .padding(.horizontal, 12)
        .padding(.vertical, 10)
        .contentShape(Rectangle())
    }
}

public struct GMenu<Content: View>: View {
    @ViewBuilder let content: Content
    @Environment(\.colorScheme) private var colorScheme

    public init(@ViewBuilder content: () -> Content) {
        self.content = content()
    }

    public var body: some View {
        VStack(spacing: 2) {
            Group(subviews: content) { rows in
                ForEach(rows) { row in
                    row.clipShape(RoundedRectangle(cornerRadius: GRadius.row, style: .continuous))
                }
            }
        }
        .padding(8)
        .frame(minWidth: 240)
        .gLiquidGlass(in: RoundedRectangle(cornerRadius: GRadius.glass, style: .continuous), interactive: false)
        .presentationCompactAdaptation(.popover)
        // A popover does not inherit the page's color scheme.
        .preferredColorScheme(colorScheme)
    }
}
#endif
