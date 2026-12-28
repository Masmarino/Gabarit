#if canImport(SwiftUI)
import SwiftUI

public struct GCloseButton: View {
    let title: String
    let glass: Bool
    let action: () -> Void
    @ScaledMetric(relativeTo: .caption) private var glyph: CGFloat = 11
    @ScaledMetric(relativeTo: .caption) private var circle: CGFloat = 28

    /// `glass`: a 44 pt disc in the system's liquid glass, as at the top of a sheet.
    public init(title: String? = nil, glass: Bool = false, action: @escaping () -> Void) {
        self.glass = glass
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

    @ViewBuilder private func cross(_ hovering: Bool, _ pressed: Bool) -> some View {
        if glass {
            Image(systemName: "xmark")
                .font(.system(size: 17, weight: .medium)).foregroundStyle(.gInk)
                .frame(width: 44, height: 44)
                .contentShape(Circle())
                .gLiquidGlass(in: Circle(), keepGlass: true)
        } else {
            flatCross(hovering, pressed)
        }
    }

    private func flatCross(_ hovering: Bool, _ pressed: Bool) -> some View {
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
