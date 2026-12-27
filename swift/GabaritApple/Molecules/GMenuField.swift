#if canImport(SwiftUI)
import SwiftUI

private struct GMenuFace: View {
    let title: String
    var hovering = false
    var pressed = false
    var open = false
    @ScaledMetric(relativeTo: .body) private var chevron: CGFloat = 10
    @Environment(\.isEnabled) private var isEnabled

    var body: some View {
        HStack(spacing: 8) {
            Text(title).font(GFont.body).foregroundStyle(.gInk).lineLimit(1)
            Image(systemName: "chevron.up.chevron.down")
                .font(.system(size: chevron, weight: .semibold))
                .foregroundStyle(.gInk2)
        }
        .padding(.leading, 14).padding(.trailing, 10)
        .frame(minHeight: GControlMetrics.compact)
        .gLiquidControl(hovering: hovering, pressed: pressed)
        .overlay { if open { Capsule().strokeBorder(.gFocusRing, lineWidth: 1.5).allowsHitTesting(false) } }
        .contentShape(Capsule())
        .opacity(isEnabled ? 1 : GOpacity.disabled)
    }
}

#if os(iOS)
struct GMenuField<Value: Hashable>: View {
    let title: String
    @Binding var selection: Value
    let options: [(value: Value, title: String)]

    private var current: String? { options.first { $0.value == selection }?.title }

    var body: some View {
        Menu {
            Picker("", selection: $selection) {
                ForEach(options, id: \.value) { option in Text(option.title).tag(option.value) }
            }
        } label: {
            GMenuFace(title: current ?? "—")
                .gTouchTarget(height: GControlMetrics.compact)
        }
        .buttonStyle(.plain)
        .accessibilityLabel(title)
        .accessibilityValue(current ?? "")
    }
}
#else
struct GMenuField<Value: Hashable>: View {
    let title: String
    @Binding var selection: Value
    let options: [(value: Value, title: String)]
    @State private var open = false
    @State private var highlighted: Int?
    @FocusState private var listFocused: Bool
    @Environment(\.colorScheme) private var colorScheme

    private var current: String? { options.first { $0.value == selection }?.title }

    var body: some View {
        Button { open.toggle() } label: {
            GLive { hovering, pressed in
                GMenuFace(title: current ?? "—", hovering: hovering, pressed: pressed, open: open)
            }
        }
        .buttonStyle(GLiveStyle())
        .onKeyPress(.upArrow) { move(-1); return .handled }
        .onKeyPress(.downArrow) { move(1); return .handled }
        .accessibilityLabel(title)
        .accessibilityValue(current ?? "")
        .popover(isPresented: $open, arrowEdge: .bottom) { list }
    }

    private var list: some View {
        ScrollView {
            VStack(spacing: 0) {
                ForEach(Array(options.enumerated()), id: \.element.value) { index, option in
                    GPickerRow(title: option.title, checked: option.value == selection, highlighted: highlighted == index) {
                        choose(option.value)
                    }
                    .onHover { if $0 { highlighted = index } }
                }
            }
        }
        .scrollBounceBehavior(.basedOnSize)
        .focusable()
        .focusEffectDisabled()
        .focused($listFocused)
        .onAppear {
            highlighted = options.firstIndex { $0.value == selection }
            // The popover's window takes the focus only once it is on screen.
            Task { @MainActor in listFocused = true }
        }
        .onKeyPress(.downArrow) { highlight(1); return .handled }
        .onKeyPress(.upArrow) { highlight(-1); return .handled }
        .onKeyPress(.return) {
            guard let highlighted else { return .ignored }
            choose(options[highlighted].value)
            return .handled
        }
        .frame(minWidth: 220, maxHeight: 340)
        .fixedSize(horizontal: false, vertical: options.count <= 8)
        // A popover does not inherit the page's color scheme.
        .preferredColorScheme(colorScheme)
    }

    private func move(_ offset: Int) {
        guard let index = options.firstIndex(where: { $0.value == selection }) else { return }
        selection = options[min(max(index + offset, 0), options.count - 1)].value
    }

    private func highlight(_ offset: Int) {
        guard !options.isEmpty else { return }
        highlighted = min(max((highlighted ?? -1) + offset, 0), options.count - 1)
    }

    private func choose(_ value: Value) {
        selection = value
        open = false
    }
}

private struct GPickerRow: View {
    let title: String
    let checked: Bool
    let highlighted: Bool
    let action: () -> Void

    var body: some View {
        Button(action: action) {
            row
        }
        .gPointer()
        .buttonStyle(.plain)
        .accessibilityAddTraits(checked ? .isSelected : [])
    }

    private var row: some View {
        HStack(spacing: 10) {
            Text(title).font(GFont.body.weight(checked ? .semibold : .regular)).foregroundStyle(GColor.textPrimary)
            Spacer(minLength: 16)
            Image(systemName: "checkmark").font(GFont.subheadline.weight(.semibold)).foregroundStyle(.gAccent)
                .opacity(checked ? 1 : 0)
        }
        .padding(.horizontal, 14).padding(.vertical, 9)
        .background(highlighted ? GColor.hover : Color.clear)
        .contentShape(Rectangle())
    }
}
#endif
#endif
