#if canImport(SwiftUI)
import SwiftUI

public extension GAnimation {
    static let hover = Animation.easeOut(duration: 0.12)
    static let press = Animation.easeOut(duration: 0.07)
}

@MainActor
func gWithAnimation(_ animation: Animation, reduceMotion: Bool, _ change: () -> Void) {
    if reduceMotion { change() } else { withAnimation(animation, change) }
}

public extension View {
    @ViewBuilder internal func gTouchTarget(height: CGFloat) -> some View {
        #if os(iOS)
        let inset = max(0, (44 - height) / 2)
        padding(.vertical, inset).contentShape(Rectangle()).padding(.vertical, -inset)
        #else
        self
        #endif
    }

    func gDimmedWhenDisabled() -> some View { modifier(GDimmed()) }

    func gPointer() -> some View { modifier(GPointer()) }
}

/// Shows a control as if the pointer were on it, for a gallery or a preview.
public enum GPointerPreview: Sendable {
    case hover, pressed
}

public extension EnvironmentValues {
    @Entry var gPointerPreview: GPointerPreview?
    @Entry internal var gButtonPressed = false
}

/// Hands the pressed state to the `GLive` inside the label.
public struct GLiveStyle: ButtonStyle {
    public init() {}

    public func makeBody(configuration: Configuration) -> some View {
        configuration.label.environment(\.gButtonPressed, configuration.isPressed)
    }
}

public struct GHover<Content: View>: View {
    let content: (Bool) -> Content

    public init(@ViewBuilder content: @escaping (_ hovering: Bool) -> Content) {
        self.content = content
    }

    public var body: some View {
        GLive { hovering, _ in content(hovering) }
    }
}

struct GLive<Content: View>: View {
    @State private var hovering = false
    @Environment(\.isEnabled) private var isEnabled
    @Environment(\.gButtonPressed) private var buttonPressed
    @Environment(\.gPointerPreview) private var preview
    let content: (Bool, Bool) -> Content

    init(@ViewBuilder content: @escaping (_ hovering: Bool, _ pressed: Bool) -> Content) {
        self.content = content
    }

    var body: some View {
        let pressed = isEnabled && (buttonPressed || preview == .pressed)
        content(isEnabled && (hovering || preview != nil), pressed)
            .onHover { hovering = $0 }
            .gPointer()
            .animation(GAnimation.hover, value: hovering)
            .animation(GAnimation.press, value: pressed)
    }
}

private struct GPointer: ViewModifier {
    @Environment(\.isEnabled) private var isEnabled

    func body(content: Content) -> some View {
        #if os(macOS)
        content.pointerStyle(isEnabled ? .link : nil)
        #else
        content
        #endif
    }
}

private struct GDimmed: ViewModifier {
    @Environment(\.isEnabled) private var isEnabled

    func body(content: Content) -> some View {
        content.opacity(isEnabled ? 1 : GOpacity.disabled)
    }
}
#endif
