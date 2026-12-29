#if canImport(SwiftUI)
import SwiftUI

/// A pill of glass over a list. `isCompact`: a disc with only its symbol ("back to the last message"), which stretches
/// into the pill and its words, on the accent, when there is something to say ("New messages").
public struct GFloatingPill: View {
    let title: String
    let symbol: String
    let isCompact: Bool
    let compactTitle: String
    let compactSymbol: String
    let action: () -> Void
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @Environment(\.gAccentTone) private var tone
    @Environment(\.gControlFace) private var face

    public init(_ title: String, symbol: String, isCompact: Bool = false, compactTitle: String? = nil,
                compactSymbol: String = "chevron.down.2", action: @escaping () -> Void) {
        self.title = title
        self.symbol = symbol
        self.isCompact = isCompact
        self.compactTitle = compactTitle ?? title
        self.compactSymbol = compactSymbol
        self.action = action
    }

    private var shape: AnyShape { face == .flat ? AnyShape(GControlShape()) : AnyShape(Capsule()) }

    public var body: some View {
        Button(action: action) {
            HStack(spacing: 0) {
                Image(systemName: isCompact ? compactSymbol : symbol)
                    .contentTransition(reduceMotion ? .identity : .symbolEffect(.replace))
                    .frame(width: 20)
                if !isCompact {
                    Text(title).lineLimit(1).fixedSize().padding(.leading, 6)
                        .transition(.opacity.combined(with: .scale(scale: 0.8, anchor: .leading)))
                }
            }
            .font(GFont.callout.weight(.semibold))
            .foregroundStyle(isCompact ? AnyShapeStyle(.gInk) : AnyShapeStyle(tone.map { Color($0.onAccent) } ?? .white))
            .padding(.horizontal, isCompact ? 12 : 16).frame(minWidth: 44, minHeight: 44)
            // The words never show past the glass while it stretches.
            .background(shape.fill(.gAccent).opacity(isCompact ? 0 : 1))
            .clipShape(shape)
            .contentShape(shape)
        }
        .buttonStyle(.plain)
        .gControlGlass(in: Capsule())
        .modifier(GFlatGround())
        .animation(reduceMotion ? nil : GAnimation.bouncy, value: isCompact)
        .accessibilityLabel(isCompact ? compactTitle : title)
    }
}
#endif
