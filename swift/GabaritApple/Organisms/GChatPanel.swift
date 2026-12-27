#if canImport(SwiftUI)
import SwiftUI

public extension View {
    func gChatPanel(isSheet: Bool = false) -> some View {
        let radius = GRadius.glass
        let shape = UnevenRoundedRectangle(topLeadingRadius: radius, bottomLeadingRadius: isSheet ? 0 : radius,
                                           bottomTrailingRadius: isSheet ? 0 : radius, topTrailingRadius: radius, style: .continuous)
        return background { GGround() }
            .clipShape(shape)
            .gGlass(.thick, in: shape)
    }

    func gChatField(isFocused: Bool, radius: CGFloat = 23) -> some View {
        let shape = RoundedRectangle(cornerRadius: radius, style: .continuous)
        return gLiquidGlass(in: shape, interactive: false)
            .overlay { if isFocused { shape.strokeBorder(.gFocusRing, lineWidth: 1.5) } }
    }
}
#endif
