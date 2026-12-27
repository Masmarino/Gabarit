#if canImport(SwiftUI)
import SwiftUI

public struct GDockMarker: View {
    let isOpen: Bool
    let isNew: Bool
    @Environment(\.colorScheme) private var scheme
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    public init(isOpen: Bool, isNew: Bool = false) {
        self.isOpen = isOpen
        self.isNew = isNew
    }

    public var body: some View {
        Capsule().fill(scheme == .dark ? Color.white : GColor.textPrimary)
            .frame(width: isOpen ? 14 : isNew ? 4 : 0, height: 2)
            .offset(y: 3)
            .animation(reduceMotion ? nil : .snappy(duration: 0.25), value: isOpen)
            .allowsHitTesting(false)
    }
}

public extension View {
    func gDockFolder(isOpen: Bool, color: Color, tileRadius: CGFloat, inset: CGFloat) -> some View {
        padding(.horizontal, isOpen ? inset : 0)
            .background {
                RoundedRectangle(cornerRadius: isOpen ? tileRadius + inset : tileRadius, style: .continuous).fill(color.opacity(0.24))
                    .padding(.vertical, -inset).opacity(isOpen ? 1 : 0)
            }
    }
}
#endif
