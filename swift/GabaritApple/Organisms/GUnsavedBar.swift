#if canImport(SwiftUI)
import SwiftUI

public struct GUnsavedTexts: Sendable {
    let title: String, reset: String, save: String, saving: String

    public init(title: String, reset: String, save: String, saving: String) {
        self.title = title
        self.reset = reset
        self.save = save
        self.saving = saving
    }
}

public struct GUnsavedBar: View {
    let texts: GUnsavedTexts
    let isSaving: Bool
    let canSave: Bool
    let onReset: () -> Void
    let onSave: () -> Void

    public init(_ texts: GUnsavedTexts, isSaving: Bool = false, canSave: Bool = true, onReset: @escaping () -> Void, onSave: @escaping () -> Void) {
        self.texts = texts
        self.isSaving = isSaving
        self.canSave = canSave
        self.onReset = onReset
        self.onSave = onSave
    }

    public var body: some View {
        ViewThatFits(in: .horizontal) {
            HStack(spacing: 12) {
                title
                Spacer(minLength: 8)
                buttons
            }
            VStack(alignment: .leading, spacing: 8) {
                title
                HStack(spacing: 12) {
                    Spacer(minLength: 0)
                    buttons
                }
            }
        }
        .padding(.leading, 18).padding(.trailing, 8).padding(.vertical, 8)
        .gLiquidGlass(in: GControlShape(), interactive: false)
        .padding(.horizontal, 16).padding(.bottom, 12)
    }

    private var title: some View {
        HStack(spacing: 12) {
            Image(systemName: "exclamationmark.circle.fill").foregroundStyle(GColor.warning)
                .accessibilityHidden(true)
            Text(texts.title).font(GFont.body.weight(.semibold)).foregroundStyle(.gInk)
                .lineLimit(1)
        }
    }

    @ViewBuilder private var buttons: some View {
        Button(texts.reset, action: onReset)
            .buttonStyle(.plain)
            .font(GFont.callout.weight(.medium))
            .foregroundStyle(.gInk2)
            .lineLimit(1)
            .disabled(isSaving)
        Button(action: onSave) {
            HStack(spacing: 6) {
                if isSaving { ProgressView().controlSize(.small).tint(GColor.onPrimary) }
                Text(isSaving ? texts.saving : texts.save).lineLimit(1)
            }
            .font(GFont.callout.weight(.semibold))
            .foregroundStyle(GColor.onPrimary)
            .padding(.horizontal, 16).padding(.vertical, 8)
            .background(canSave ? GColor.primary : GColor.textDiscret, in: GControlShape())
        }
        .buttonStyle(.plain)
        .disabled(isSaving || !canSave)
        .keyboardShortcut("s", modifiers: .command)
    }
}
#endif
