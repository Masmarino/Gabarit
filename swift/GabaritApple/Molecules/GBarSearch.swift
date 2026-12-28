#if canImport(SwiftUI)
import SwiftUI

/// The search field of a page's top band: 32 pt high, the magnifier or the clear cross at its end.
public struct GBarSearchField: View {
    @Binding var text: String
    let prompt: String
    let focus: FocusState<Bool>.Binding
    let onSubmit: () -> Void

    public init(text: Binding<String>, prompt: String, focus: FocusState<Bool>.Binding, onSubmit: @escaping () -> Void) {
        _text = text
        self.prompt = prompt
        self.focus = focus
        self.onSubmit = onSubmit
    }

    public var body: some View {
        HStack(spacing: 6) {
            TextField(prompt, text: $text, prompt: Text(prompt).foregroundStyle(.gInk2))
                .textFieldStyle(.plain).foregroundStyle(.gInk).lineLimit(1)
                .focused(focus)
                .autocorrectionDisabled()
                #if os(iOS)
                .textInputAutocapitalization(.never)
                #endif
                .submitLabel(.search)
                .onSubmit(onSubmit)
            if text.isEmpty {
                Image(systemName: "magnifyingglass").font(.system(size: 12, weight: .semibold)).foregroundStyle(.gInk2)
                    .accessibilityHidden(true)
            } else {
                Button { text = "" } label: {
                    Image(systemName: "xmark.circle.fill").foregroundStyle(.gInk2)
                        .frame(width: 44, height: 44).contentShape(Rectangle())
                }
                .buttonStyle(.plain)
                .padding(.trailing, -14)
                .accessibilityLabel(gText("Clear the search"))
            }
        }
        .font(GFont.body)
        .padding(.horizontal, 14)
        .frame(height: 32)
        .gLiquidGlass()
        .overlay {
            if focus.wrappedValue { GControlShape().strokeBorder(.gFocusRing, lineWidth: 1.5).allowsHitTesting(false) }
        }
        .frame(minHeight: 44)
        .contentShape(Rectangle())
        .onTapGesture { focus.wrappedValue = true }
    }
}

public extension View {
    /// The panel under the band's search field: thick glass, 420 pt wide.
    func gBarSearchPanel() -> some View {
        environment(\.gInGlass, true)
            .gGlass(.thick)
            .frame(maxWidth: 420)
    }
}
#endif
