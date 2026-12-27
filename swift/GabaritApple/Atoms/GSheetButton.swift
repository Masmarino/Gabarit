#if canImport(SwiftUI)
import SwiftUI

public struct GSheetButton: View {
    let title: String
    var variant: GButtonVariant
    let action: () -> Void

    public init(title: String, variant: GButtonVariant = .primary, action: @escaping () -> Void) {
        self.title = title
        self.variant = variant
        self.action = action
    }

    public var body: some View {
        Button(action: action) { Text(title).frame(maxWidth: .infinity) }
            .buttonStyle(GButtonStyle(variant: variant, compact: false))
            .keyboardShortcut(variant == .primary ? .defaultAction : nil)
            .gFormBare()
    }
}
#endif
