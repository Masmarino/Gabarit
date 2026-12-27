#if canImport(SwiftUI)
import SwiftUI

/// Lights a row under the pointer; inside a form card, the whole row lights up.
public struct GRowHover: ViewModifier {
    var enabled: Bool
    var outset: CGFloat
    @State private var hovering = false
    @Environment(\.isEnabled) private var isEnabled
    @Environment(\.gFormCardRow) private var inCard
    @Environment(\.gButtonPressed) private var buttonPressed
    @Environment(\.gPointerPreview) private var preview

    public init(enabled: Bool = true, outset: CGFloat = 8) {
        self.enabled = enabled
        self.outset = outset
    }

    public func body(content: Content) -> some View {
        let lit = (hovering || preview != nil) && enabled && isEnabled
        let held = enabled && isEnabled && (buttonPressed || preview == .pressed)
        content
            .opacity(held ? 0.6 : 1)
            .animation(GAnimation.press, value: held)
            #if os(macOS)
            .background {
                if !inCard {
                    RoundedRectangle(cornerRadius: GRadius.row, style: .continuous)
                        .fill(GColor.rowHover)
                        .padding(.horizontal, -outset).padding(.vertical, -outset / 2)
                        .opacity(lit ? 1 : 0)
                }
            }
            .preference(key: GRowLitKey.self, value: lit)
            .onHover { hovering = $0 }
            .gPointer()
            .animation(GAnimation.hover, value: hovering)
            #endif
    }
}

struct GRowLitKey: PreferenceKey {
    static let defaultValue = false
    static func reduce(value: inout Bool, nextValue: () -> Bool) { value = value || nextValue() }
}

/// A row of a form card, for a card built by hand: the whole row lights up under the pointer.
public struct GFormCardRow<Row: View>: View {
    @ViewBuilder let row: Row
    @State private var lit = false

    public init(@ViewBuilder row: () -> Row) {
        self.row = row()
    }

    public var body: some View {
        row
            .environment(\.gFormCardRow, true)
            .onPreferenceChange(GRowLitKey.self) { lit = $0 }
            .background {
                RoundedRectangle(cornerRadius: GRadius.row, style: .continuous)
                    .fill(GColor.rowHover)
                    .padding(.horizontal, 8).padding(.vertical, 1)
                    .opacity(lit ? 1 : 0)
            }
            .animation(GAnimation.hover, value: lit)
    }
}
#endif
