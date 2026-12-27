#if canImport(SwiftUI)
import SwiftUI

public struct GEntityIcon<Placeholder: View>: View {
    let image: Image?
    let size: CGFloat
    let radius: CGFloat
    let fits: Bool
    let rim: Color?
    let placeholder: Placeholder

    public init(image: Image?, size: CGFloat, radius: CGFloat, fits: Bool = false, rim: Color? = nil,
                @ViewBuilder placeholder: () -> Placeholder) {
        self.image = image
        self.size = size
        self.radius = radius
        self.fits = fits
        self.rim = rim
        self.placeholder = placeholder()
    }

    public var body: some View {
        let shape = RoundedRectangle(cornerRadius: radius, style: .continuous)
        ZStack {
            if let image {
                image.resizable().aspectRatio(contentMode: fits ? .fit : .fill)
            } else {
                placeholder
            }
        }
        .frame(width: size, height: size)
        .clipShape(shape)
        .overlay { if let rim { shape.strokeBorder(rim, lineWidth: 2) } }
    }
}

public struct GInitials: View {
    let letters: String
    let size: CGFloat
    let share: CGFloat
    let ground: AnyShapeStyle

    public init(_ letters: String, size: CGFloat, share: CGFloat = 0.36, ground: some ShapeStyle) {
        self.letters = letters
        self.size = size
        self.share = share
        self.ground = AnyShapeStyle(ground)
    }

    public var body: some View {
        ZStack {
            Rectangle().fill(ground)
            Text(letters).font(.system(size: size * share, weight: .semibold, design: .rounded)).foregroundStyle(.white)
        }
    }
}

public struct GSymbolFill: View {
    let symbol: String
    let font: Font
    let ink: Color
    let ground: Color

    public init(_ symbol: String, font: Font, ink: Color = .white, ground: Color) {
        self.symbol = symbol
        self.font = font
        self.ink = ink
        self.ground = ground
    }

    public var body: some View {
        ZStack {
            ground
            Image(systemName: symbol).font(font).foregroundStyle(ink)
        }
    }
}
#endif
