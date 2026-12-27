#if canImport(SwiftUI)
import SwiftUI

public struct GButtonStyle: ButtonStyle {
    @Environment(\.isEnabled) private var isEnabled
    @Environment(\.gPointerPreview) private var preview
    public var variant: GButtonVariant
    public var compact: Bool

    public init(variant: GButtonVariant = .secondary, compact: Bool = true) {
        self.variant = variant
        self.compact = compact
    }

    public func makeBody(configuration: Configuration) -> some View {
        let pressed = configuration.isPressed || (preview == .pressed && isEnabled)
        GHover { hovering in
            face(configuration, hovering: hovering, pressed: pressed)
        }
    }

    private func face(_ configuration: Configuration, hovering: Bool, pressed: Bool) -> some View {
        configuration.label
            .font(GFont.body.weight(variant == .ghost ? .medium : .semibold))
            .foregroundStyle(foreground(configuration.role))
            .padding(.horizontal, compact ? 14 : 18)
            .frame(minHeight: height)
            .modifier(GGlassControl(shape: Capsule(), prominent: prominent, hovering: hovering, pressed: pressed))
            .modifier(GDestructiveWash(active: configuration.role == .destructive && prominent == nil, hovering: hovering, pressed: pressed))
            .opacity(isEnabled ? 1 : GOpacity.disabled)
            .contentShape(Capsule())
            .gTouchTarget(height: height)
    }

    private var height: CGFloat { compact ? GControlMetrics.button : GControlMetrics.large }

    private var prominent: GProminentTint? {
        switch variant {
        case .primary: .ink
        case .danger: .danger
        case .secondary, .ghost: nil
        }
    }

    private func foreground(_ role: ButtonRole?) -> AnyShapeStyle {
        switch variant {
        case .primary: AnyShapeStyle(GOnProminent(.ink))
        case .danger: AnyShapeStyle(GOnProminent(.danger))
        case .secondary, .ghost: role == .destructive ? AnyShapeStyle(GDestructiveInk()) : AnyShapeStyle(.gInk)
        }
    }
}

public extension ButtonStyle where Self == GButtonStyle {
    static var gGlass: GButtonStyle { GButtonStyle(variant: .secondary) }

    static var gGlassProminent: GButtonStyle { GButtonStyle(variant: .primary) }
}

struct GDestructiveInk: ShapeStyle {
    func resolve(in environment: EnvironmentValues) -> Color.Resolved {
        environment.gResolvedGround.mode == .light ? GTone.error.text.resolve(in: environment) : GInk(.primary).resolve(in: environment)
    }
}

private struct GDestructiveWash: ViewModifier {
    let active: Bool
    let hovering: Bool
    let pressed: Bool
    @Environment(\.gResolvedGround) private var ground

    func body(content: Content) -> some View {
        if active, ground.mode == .dark {
            content.background { Capsule().fill(Color(GPaletteValues.red400).opacity(0.3)).allowsHitTesting(false) }
        } else {
            content
        }
    }
}

public struct GPressStyle: ButtonStyle {
    @Environment(\.isEnabled) private var isEnabled
    @Environment(\.gPointerPreview) private var preview

    public init() {}

    public func makeBody(configuration: Configuration) -> some View {
        let pressed = configuration.isPressed || (preview == .pressed && isEnabled)
        GHover { hovering in
            configuration.label
                .background(pressed ? GColor.press : (hovering ? GColor.hover : Color.clear))
                .opacity(isEnabled ? 1 : GOpacity.disabled)
        }
    }
}
#endif
