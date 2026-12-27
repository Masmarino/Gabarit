#if canImport(SwiftUI)
import SwiftUI

public struct GSuggestionList<Item: Identifiable, Row: View>: View {
    let title: String
    let items: [Item]
    let selected: Int
    let rowPadding: CGFloat
    let onChoose: (Item) -> Void
    let row: (Item) -> Row

    public init(_ title: String, items: [Item], selected: Int, rowPadding: CGFloat = 6, onChoose: @escaping (Item) -> Void,
                @ViewBuilder row: @escaping (Item) -> Row) {
        self.title = title
        self.items = items
        self.selected = selected
        self.rowPadding = rowPadding
        self.onChoose = onChoose
        self.row = row
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            Text(title).font(GFont.caption2.weight(.semibold)).foregroundStyle(.gInk2)
                .padding(.horizontal, 14).padding(.top, 8).padding(.bottom, 4)
            ForEach(Array(items.enumerated()), id: \.element.id) { index, item in
                Button { onChoose(item) } label: {
                    HStack(spacing: 10) { row(item) }
                        .padding(.horizontal, 12).padding(.vertical, rowPadding)
                        .background(index == selected ? GColor.accent.opacity(0.16) : .clear, in: RoundedRectangle(cornerRadius: 8))
                        .contentShape(Rectangle())
                }
                .buttonStyle(.plain)
                // Chosen as the finger lands: a tap would first close the keyboard, and the list with it.
                .highPriorityGesture(LongPressGesture(minimumDuration: 0).onEnded { _ in onChoose(item) })
                .accessibilityAddTraits(index == selected ? .isSelected : [])
            }
        }
        .padding(.bottom, 6)
        .frame(maxWidth: .infinity, alignment: .leading)
        .gCardDepth(RoundedRectangle(cornerRadius: 14, style: .continuous), fill: GColor.surfaceOpaque)
        .overlay(RoundedRectangle(cornerRadius: 14, style: .continuous).strokeBorder(GColor.hairline, lineWidth: 1))
        .shadow(color: .black.opacity(0.12), radius: 12, y: 4)
        .padding(.horizontal, 12)
        .transition(.move(edge: .bottom).combined(with: .opacity))
    }
}

public struct GSuggestionAction {
    let title: String
    let run: () -> Void

    public init(_ title: String, run: @escaping () -> Void) {
        self.title = title
        self.run = run
    }
}

public struct GSuggestion: View {
    let title: String
    let detail: String
    let warning: String?
    let symbol: String
    let isDone: Bool
    let onAccept: () -> Void
    let undo: GSuggestionAction?
    let dismiss: GSuggestionAction

    public init(_ title: String, detail: String, warning: String? = nil, symbol: String, isDone: Bool, undo: GSuggestionAction? = nil,
                dismiss: GSuggestionAction, onAccept: @escaping () -> Void) {
        self.title = title
        self.detail = detail
        self.warning = warning
        self.symbol = symbol
        self.isDone = isDone
        self.undo = undo
        self.dismiss = dismiss
        self.onAccept = onAccept
    }

    public var body: some View {
        let shape = RoundedRectangle(cornerRadius: 14, style: .continuous)
        HStack(spacing: 8) {
            Button { if !isDone { onAccept() } } label: {
                HStack(spacing: 8) {
                    Image(systemName: isDone ? "checkmark.circle.fill" : symbol).font(GFont.callout)
                        .foregroundStyle(isDone ? GTone.success.base : GColor.accent)
                    VStack(alignment: .leading, spacing: 1) {
                        Text(title).font(GFont.caption.weight(.semibold)).foregroundStyle(.gInk)
                        Text(detail).font(GFont.caption2).foregroundStyle(.gInk2).lineLimit(2)
                        if !isDone, let warning {
                            Label(warning, systemImage: "exclamationmark.triangle.fill").font(GFont.caption2).foregroundStyle(.orange).lineLimit(1)
                        }
                    }
                }
            }
            .buttonStyle(.plain)
            .disabled(isDone)
            if isDone, let undo {
                Button(undo.title, action: undo.run)
                    .font(GFont.caption.weight(.semibold)).foregroundStyle(.gAccentText)
                    .buttonStyle(.plain).padding(.horizontal, 4)
            } else if !isDone {
                GDismissButton(dismiss.title, size: 22, font: .system(size: 10, weight: .bold), action: dismiss.run)
            }
        }
        .padding(.leading, 10).padding(.trailing, 6).padding(.vertical, 7)
        .gCardDepth(shape)
        .overlay { shape.strokeBorder(GColor.accent.opacity(isDone ? 0.15 : 0.35), lineWidth: 1) }
    }
}
#endif
