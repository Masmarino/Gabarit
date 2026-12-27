#if canImport(SwiftUI)
import SwiftUI

public struct GMediaProgress: View {
    let value: Double
    let radius: CGFloat

    public init(_ value: Double, radius: CGFloat = GRadius.glass) {
        self.value = value
        self.radius = radius
    }

    public var body: some View {
        ZStack {
            RoundedRectangle(cornerRadius: radius, style: .continuous).fill(.black.opacity(0.35))
            ProgressView(value: value).progressViewStyle(.circular).tint(.white).controlSize(.large)
        }
    }
}

public extension View {
    func gMediaRim(radius: CGFloat = GRadius.xl) -> some View {
        let shape = RoundedRectangle(cornerRadius: radius, style: .continuous)
        return clipShape(shape)
            .overlay { shape.strokeBorder(GColor.hairline, lineWidth: 1) }
            .gShadow(GShadowValues.card)
    }
}
#endif
