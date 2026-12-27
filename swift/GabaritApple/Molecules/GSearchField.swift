#if canImport(SwiftUI)
import SwiftUI

public struct GSearchField: View {
    @Binding var text: String
    let prompt: String
    var focus: FocusState<Bool>.Binding?
    var onSubmit: () -> Void
    @FocusState private var focused: Bool
    @Environment(\.isEnabled) private var isEnabled
    @Environment(\.colorSchemeContrast) private var contrast

    public init(text: Binding<String>, prompt: String, focus: FocusState<Bool>.Binding? = nil, onSubmit: @escaping () -> Void = {}) {
        _text = text
        self.prompt = prompt
        self.focus = focus
        self.onSubmit = onSubmit
    }

    public var body: some View {
        let shape = GControlShape()
        HStack(spacing: 8) {
            Image(systemName: "magnifyingglass").foregroundStyle(.gInk2).accessibilityHidden(true)
            field
            if !text.isEmpty {
                Button { text = "" } label: {
                    Image(systemName: "xmark.circle.fill").foregroundStyle(.gInk2)
                        .frame(width: GControlMetrics.height, height: GControlMetrics.height).contentShape(Rectangle())
                }
                .buttonStyle(.plain)
                .padding(.trailing, -10)
                .accessibilityLabel(gText("Clear the search"))
            }
        }
        .font(GFont.body)
        .padding(.horizontal, 14)
        .frame(minHeight: GControlMetrics.height)
        .background { shape.fill(Color.clear).contentShape(shape).onTapGesture { put() } }
        .gGlassHollow(in: shape)
        .overlay {
            if writing { shape.strokeBorder(.gFocusRing, lineWidth: 1.5).allowsHitTesting(false) }
            else if contrast == .increased { shape.strokeBorder(.gInk, lineWidth: 1).allowsHitTesting(false) }
        }
        .opacity(isEnabled ? 1 : GOpacity.disabled)
    }

    private var writing: Bool { focus?.wrappedValue ?? focused }

    private func put() { if let focus { focus.wrappedValue = true } else { focused = true } }

    private var field: some View {
        TextField(prompt, text: $text, prompt: Text(prompt).foregroundStyle(.gInk2))
            .textFieldStyle(.plain).foregroundStyle(.gInk)
            .focused(focus ?? $focused)
            .autocorrectionDisabled()
            #if os(iOS)
            .textInputAutocapitalization(.never)
            #endif
            .submitLabel(.search)
            .onSubmit(onSubmit)
    }
}
#endif
