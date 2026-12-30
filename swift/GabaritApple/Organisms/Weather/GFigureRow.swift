#if canImport(SwiftUI)
import SwiftUI

/// A measure in one line, which shows itself on the curve above when chosen.
public struct GFigureRow: View {
    let title: String
    let value: String
    let note: String
    let chosen: Bool
    let action: () -> Void

    public init(_ title: String, value: String, note: String, chosen: Bool, action: @escaping () -> Void) {
        self.title = title
        self.value = value
        self.note = note
        self.chosen = chosen
        self.action = action
    }

    public var body: some View {
        Button(action: action) {
            ViewThatFits(in: .horizontal) {
                HStack(spacing: 8) {
                    name
                    Spacer(minLength: 8)
                    Text(value).fontWeight(.semibold)
                    Text(note).foregroundStyle(GColor.textSecondary)
                }
                .lineLimit(1)
                VStack(alignment: .leading, spacing: 2) {
                    HStack {
                        name
                        Spacer(minLength: 8)
                        Text(value).fontWeight(.semibold)
                    }
                    Text(note).foregroundStyle(GColor.textSecondary)
                }
            }
            .font(GFont.callout.monospacedDigit())
            .foregroundStyle(GColor.textPrimary)
            .padding(.horizontal, 12)
            .padding(.vertical, 6)
            .frame(minHeight: 44)
            .background {
                if chosen { RoundedRectangle(cornerRadius: GRadius.glass, style: .continuous).fill(GColor.textPrimary.opacity(0.07)) }
            }
            .contentShape(.rect)
        }
        .buttonStyle(.plain)
        .accessibilityElement(children: .ignore)
        .accessibilityLabel([title, value, note].filter { !$0.isEmpty }.joined(separator: ", "))
        .accessibilityAddTraits(chosen ? [.isButton, .isSelected] : .isButton)
    }

    private var name: some View { Text(title).fontWeight(chosen ? .semibold : .regular) }
}
#endif
