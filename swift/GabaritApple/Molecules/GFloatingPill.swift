#if canImport(SwiftUI)
import SwiftUI

public struct GFloatingPill: View {
    let title: String
    let symbol: String
    let action: () -> Void

    public init(_ title: String, symbol: String, action: @escaping () -> Void) {
        self.title = title
        self.symbol = symbol
        self.action = action
    }

    public var body: some View {
        Button(action: action) {
            Label(title, systemImage: symbol)
                .font(GFont.callout.weight(.semibold))
                .foregroundStyle(.gInk)
                .padding(.horizontal, 16).frame(minHeight: 44)
                .contentShape(Capsule())
        }
        .buttonStyle(.plain)
        .gLiquidGlass(in: Capsule(), keepGlass: true)
    }
}
#endif
