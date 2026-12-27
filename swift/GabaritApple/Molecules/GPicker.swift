#if canImport(SwiftUI)
import SwiftUI

public struct GPicker<Value: Hashable>: View {
    let title: String
    @Binding var selection: Value
    let options: [(value: Value, title: String)]
    let style: GPickerStyle
    let detail: String?

    public init(_ title: String, selection: Binding<Value>, options: [(Value, String)], style: GPickerStyle = .menu,
                detail: String? = nil) {
        self.title = title
        _selection = selection
        self.options = options.map { (value: $0.0, title: $0.1) }
        self.style = style
        self.detail = detail
    }

    public var body: some View {
        Group {
            if style == .chips {
                below
            } else {
                ViewThatFits(in: .horizontal) {
                    HStack(alignment: .center, spacing: 12) {
                        label
                        control
                    }
                    below
                }
            }
        }
        .accessibilityElement(children: .contain)
        .accessibilityLabel(title)
    }

    private var below: some View {
        VStack(alignment: .leading, spacing: 10) {
            label
            control
        }
    }

    @ViewBuilder private var control: some View {
        switch style {
        case .menu: GMenuField(title: title, selection: $selection, options: options)
        case .chips: GChips(selection: $selection, options: options)
        }
    }

    @ViewBuilder private var label: some View {
        if !title.isEmpty {
            HStack(spacing: 12) {
                VStack(alignment: .leading, spacing: 2) {
                    Text(title).font(GFont.body).foregroundStyle(GColor.textPrimary).accessibilityHidden(true)
                    if let detail {
                        Text(detail).font(GFont.caption).foregroundStyle(GColor.textDiscret).fixedSize(horizontal: false, vertical: true)
                    }
                }
                Spacer(minLength: 12)
            }
        }
    }
}

private struct GChips<Value: Hashable>: View {
    @Binding var selection: Value
    let options: [(value: Value, title: String)]
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    var body: some View {
        HStack(spacing: 6) {
            ForEach(options, id: \.value) { option in
                let current = option.value == selection
                Button { gWithAnimation(GAnimation.bouncy, reduceMotion: reduceMotion) { selection = option.value } } label: {
                    GLive { hovering, pressed in
                        Text(option.title)
                            .font(GFont.callout.weight(current ? .semibold : .medium))
                            .foregroundStyle(current ? AnyShapeStyle(GOnProminent(.accent)) : AnyShapeStyle(.gInk))
                            .padding(.horizontal, 14)
                            .frame(minHeight: GControlMetrics.compact)
                            .gLiquidControl(prominent: current ? .accent : nil, hovering: hovering, pressed: pressed)
                            .contentShape(Capsule())
                            .gTouchTarget(height: GControlMetrics.compact)
                    }
                }
                .buttonStyle(GLiveStyle())
                .accessibilityAddTraits(current ? .isSelected : [])
            }
        }
        .gDimmedWhenDisabled()
        .fixedSize()
    }
}
#endif
