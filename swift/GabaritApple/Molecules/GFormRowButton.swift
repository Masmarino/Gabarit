#if canImport(SwiftUI)
import SwiftUI

public struct GFormRowButtonStyle: ButtonStyle {
    public init() {}

    public func makeBody(configuration: Configuration) -> some View {
        GFormRowButton(configuration: configuration)
    }
}

extension EnvironmentValues {
    @Entry var gFormRowButtonCompact = false
}

extension View {
    func gCompactRowButton() -> some View { environment(\.gFormRowButtonCompact, true) }
}

private struct GFormRowButton: View {
    let configuration: ButtonStyleConfiguration
    @Environment(\.isEnabled) private var isEnabled
    @Environment(\.gFormRowButtonCompact) private var compact

    var body: some View {
        configuration.label
            .font(GFont.body)
            .foregroundStyle(configuration.role == .destructive ? AnyShapeStyle(GTone.error.text) : AnyShapeStyle(.gAccentText))
            .frame(maxWidth: compact ? nil : .infinity, alignment: .leading)
            .contentShape(Rectangle())
            .opacity(isEnabled ? 1 : GOpacity.disabled)
            .modifier(GRowHover())
            .environment(\.gButtonPressed, configuration.isPressed)
    }
}

struct GFormRowLabelStyle: LabelStyle {
    @ScaledMetric(relativeTo: .body) private var column: CGFloat = 32

    func makeBody(configuration: Configuration) -> some View {
        HStack(spacing: 8) {
            configuration.icon.frame(width: column)
            configuration.title
        }
    }
}

struct GHeaderLabelStyle: LabelStyle {
    func makeBody(configuration: Configuration) -> some View {
        HStack(spacing: 6) {
            configuration.icon.foregroundStyle(.gInk2).imageScale(.small)
            configuration.title
        }
    }
}

public struct GCompactLabelStyle: LabelStyle {
    public init() {}

    public func makeBody(configuration: Configuration) -> some View {
        HStack(spacing: 3) {
            configuration.icon.imageScale(.small)
            configuration.title
        }
    }
}
#endif
