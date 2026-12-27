#if canImport(SwiftUI)
import SwiftUI

public struct GInitialFill: View {
    let name: String
    let color: Color
    let size: CGFloat

    public init(name: String, color: Color, size: CGFloat) {
        self.name = name
        self.color = color
        self.size = size
    }

    public var body: some View {
        ZStack {
            LinearGradient.gOwnColor(color)
            Text(String(name.prefix(1)).uppercased())
                .font(.system(size: size * 0.45, weight: .semibold, design: .rounded))
                .foregroundStyle(.white)
        }
    }
}

public extension LinearGradient {
    static func gOwnColor(_ color: Color) -> LinearGradient {
        LinearGradient(colors: [color.opacity(0.95), color.opacity(0.65)], startPoint: .top, endPoint: .bottom)
    }
}

public struct GAvatar: View {
    let name: String
    let color: Color
    let size: CGFloat
    let image: Image?
    let pulsing: Bool
    @State private var pulse = false

    public init(name: String, color: Color, size: CGFloat, image: Image? = nil, pulsing: Bool = false) {
        self.name = name
        self.color = color
        self.size = size
        self.image = image
        self.pulsing = pulsing
    }

    public var body: some View {
        ZStack {
            if let image {
                image.resizable().scaledToFill()
            } else {
                GInitialFill(name: name, color: color, size: size)
            }
        }
        .frame(width: size, height: size)
        .clipShape(Circle())
        .overlay(Circle().strokeBorder(.white.opacity(0.85), lineWidth: max(1, size / 18)))
        .overlay {
            if pulsing {
                Circle().stroke(color, lineWidth: 2)
                    .scaleEffect(pulse ? 1.35 : 1.05)
                    .opacity(pulse ? 0 : 0.9)
                    .animation(.easeOut(duration: 1.1).repeatForever(autoreverses: false), value: pulse)
                    .onAppear { pulse = true }
            }
        }
        .accessibilityLabel(name)
    }
}

public struct GPhotoDisc: View {
    let image: Image?
    let size: CGFloat

    public init(image: Image?, size: CGFloat) {
        self.image = image
        self.size = size
    }

    public var body: some View {
        Group {
            if let image {
                image.resizable().scaledToFill()
            } else {
                Image(systemName: "person.fill").font(.system(size: size * 0.42)).foregroundStyle(.gInk2)
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
                    .background(GColor.track)
            }
        }
        .frame(width: size, height: size)
        .clipShape(Circle())
        .overlay { Circle().strokeBorder(GColor.hairline, lineWidth: 1) }
    }
}

public struct GAvatarStack<Item: Hashable, Avatar: View>: View {
    let items: [Item]
    let size: CGFloat
    let limit: Int
    let avatar: (Item) -> Avatar

    public init(_ items: [Item], size: CGFloat, limit: Int = 3, @ViewBuilder avatar: @escaping (Item) -> Avatar) {
        self.items = items
        self.size = size
        self.limit = limit
        self.avatar = avatar
    }

    public var body: some View {
        HStack(spacing: -size * 0.32) {
            ForEach(items.prefix(limit), id: \.self) { avatar($0) }
            if items.count > limit {
                Text("+\(items.count - limit)").font(.system(size: size * 0.42, weight: .semibold))
                    .frame(width: size, height: size)
                    .background(Circle().fill(.gray.opacity(0.6)))
                    .foregroundStyle(.white)
            }
        }
    }
}

public struct GInitialDisc: View {
    let letter: String
    let size: CGFloat
    let font: Font
    let ink: Color
    let ground: Color

    public init(_ letter: String, size: CGFloat, font: Font, ink: Color = .white, ground: Color) {
        self.letter = letter
        self.size = size
        self.font = font
        self.ink = ink
        self.ground = ground
    }

    public var body: some View {
        Circle().fill(ground).frame(width: size, height: size)
            .overlay { Text(letter).font(font).foregroundStyle(ink) }
    }
}
#endif
