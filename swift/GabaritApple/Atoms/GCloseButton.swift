#if canImport(SwiftUI)
import SwiftUI

public struct GCloseButton: View {
    let title: String
    let action: () -> Void
    @ScaledMetric(relativeTo: .caption) private var glyph: CGFloat = 11
    @ScaledMetric(relativeTo: .caption) private var circle: CGFloat = 28

    public init(title: String? = nil, action: @escaping () -> Void) {
        self.title = title ?? gText("Close")
        self.action = action
    }

    public var body: some View {
        Button(action: action) {
            GLive { hovering, pressed in cross(hovering, pressed) }
        }
        .buttonStyle(GLiveStyle())
        .gDimmedWhenDisabled()
        .keyboardShortcut(.cancelAction)
        #if os(macOS)
        .help(gText("\(title) (Esc)"))
        #endif
        .accessibilityLabel(title)
    }

    private func cross(_ hovering: Bool, _ pressed: Bool) -> some View {
        Image(systemName: "xmark")
            .font(.system(size: glyph, weight: .bold))
            .foregroundStyle(hovering ? AnyShapeStyle(.gInk) : AnyShapeStyle(.gInk2))
            .frame(width: circle, height: circle)
            .gLiquidControl(in: Circle(), hovering: hovering, pressed: pressed)
            #if os(iOS)
            .padding(8)
            .contentShape(Rectangle())
            .padding(-8)
            #else
            .contentShape(Circle())
            #endif
    }
}
#endif
