#if canImport(SwiftUI)
import SwiftUI

public struct GToggleStyle: ToggleStyle {
    public init() {}

    public func makeBody(configuration: Configuration) -> some View {
        GToggleRow(configuration: configuration)
    }
}

private struct GToggleRow: View {
    let configuration: ToggleStyleConfiguration
    @Environment(\.isEnabled) private var isEnabled

    var body: some View {
        // Not in an animation: it would animate everything the setting changes on the page.
        Button { configuration.isOn.toggle() } label: { GLive { hovering, pressed in row(hovering, pressed) } }
            .buttonStyle(GLiveStyle())
            .accessibilityElement(children: .combine)
            .accessibilityAddTraits(.isToggle)
            .accessibilityValue(configuration.isOn ? gText("on") : gText("off"))
    }

    private func row(_ hovering: Bool, _ pressed: Bool) -> some View {
        HStack(alignment: .center, spacing: 12) {
            VStack(alignment: .leading, spacing: 2) {
                Group(subviews: configuration.label) { parts in
                    if let title = parts.first {
                        title.font(GFont.body).foregroundStyle(GColor.textPrimary)
                    }
                    ForEach(parts.dropFirst()) { detail in
                        detail.font(GFont.caption).foregroundStyle(GColor.textDiscret)
                            .fixedSize(horizontal: false, vertical: true)
                    }
                }
            }
            Spacer(minLength: 12)
            GSwitch(isOn: configuration.isOn, hovering: hovering, pressed: pressed)
        }
        .opacity(isEnabled ? 1 : GOpacity.disabled)
        .contentShape(Rectangle())
    }
}

struct GSwitch: View {
    let isOn: Bool
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @Environment(\.colorSchemeContrast) private var contrast
    #if os(macOS)
    private let size = CGSize(width: 36, height: 20)
    #else
    private let size = CGSize(width: 46, height: 28)
    #endif

    var hovering = false
    var pressed = false

    init(isOn: Bool, hovering: Bool = false, pressed: Bool = false) {
        self.isOn = isOn
        self.hovering = hovering
        self.pressed = pressed
    }

    var body: some View {
        Capsule()
            .fill(isOn ? AnyShapeStyle(GAccentStyle(.accent).shadow(.inner(color: .black.opacity(0.12), radius: 1.5, y: 1))) : AnyShapeStyle(GColor.track.gHollow()))
            .overlay { Capsule().strokeBorder(isOn ? Color.clear : hovering || contrast == .increased ? GColor.border : GColor.border.opacity(0.35), lineWidth: 1) }
            .frame(width: size.width, height: size.height)
            .gGlow(radius: hovering ? 7 : 5, active: isOn)
            .overlay(alignment: isOn ? .trailing : .leading) {
                knob.padding(2)
            }
            .animation(reduceMotion ? nil : .snappy(duration: 0.18), value: isOn)
            .animation(reduceMotion ? nil : GAnimation.bouncy, value: pressed)
            .accessibilityHidden(true)
    }

    @ViewBuilder private var knob: some View {
        let side = size.height - 4
        let grown = pressed && !reduceMotion
        if pressed {
            Color.clear
                .gLiquidControl(pressed: true)
                .frame(width: grown ? side * 1.5 : side, height: grown ? side * 1.2 : side)
        } else {
            GKnob()
                .frame(width: side, height: side)
                .shadow(color: .black.opacity(0.18), radius: 1.5, y: 1)
        }
    }
}
#endif
