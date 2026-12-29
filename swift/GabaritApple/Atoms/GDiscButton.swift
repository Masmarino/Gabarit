#if canImport(SwiftUI)
import SwiftUI

public struct GOverMediaFace: View {
    let symbol: String

    public init(_ symbol: String) { self.symbol = symbol }

    public var body: some View {
        Image(systemName: symbol).font(GFont.headline).foregroundStyle(.white)
            .contentTransition(.symbolEffect(.replace))
            .frame(width: 44, height: 44).background(.ultraThinMaterial, in: Circle())
    }
}

public struct GOverMediaButton: View {
    let symbol: String
    let title: String
    let action: () -> Void

    public init(_ symbol: String, title: String, action: @escaping () -> Void) {
        self.symbol = symbol
        self.title = title
        self.action = action
    }

    public var body: some View {
        Button(action: action) { GOverMediaFace(symbol) }
            .buttonStyle(.plain)
            .accessibilityLabel(title)
    }
}

/// The accented "+" of a section header: a disc on glass, a rounded square when controls are flat.
public struct GAddButton: View {
    let title: String
    let action: () -> Void
    @Environment(\.gControlFace) private var face

    public init(_ title: String, action: @escaping () -> Void) {
        self.title = title
        self.action = action
    }

    public var body: some View {
        Button(action: action) {
            Image(systemName: "plus").font(.system(size: 15, weight: .semibold)).foregroundStyle(.white)
                .frame(width: 30, height: 30)
                .background(GColor.accent, in: face == .flat ? AnyShape(RoundedRectangle(cornerRadius: GRadius.row, style: .continuous)) : AnyShape(Circle()))
                .frame(width: 34, height: 34).contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .accessibilityLabel(title)
        .help(title)
    }
}

struct GDismissButton: View {
    let title: String
    let size: CGFloat
    let font: Font
    let action: () -> Void

    init(_ title: String, size: CGFloat = 26, font: Font = GFont.caption.weight(.bold), action: @escaping () -> Void) {
        self.title = title
        self.size = size
        self.font = font
        self.action = action
    }

    var body: some View {
        Button(action: action) { GSymbolDisc("xmark", size: size, font: font, ink: .gInk2, ground: GColor.track) }
            .buttonStyle(.plain)
            .accessibilityLabel(title)
    }
}

public struct GComposerFace: View {
    let symbol: String
    let size: CGFloat
    let glyph: CGFloat
    let tint: AnyShapeStyle

    public init(_ symbol: String, size: CGFloat, glyph: CGFloat = 18, tint: some ShapeStyle = .gInk) {
        self.symbol = symbol
        self.size = size
        self.glyph = glyph
        self.tint = AnyShapeStyle(tint)
    }

    public var body: some View {
        Image(systemName: symbol).font(.system(size: glyph, weight: .semibold)).foregroundStyle(tint)
            .frame(width: size, height: size)
            .gControlGlass(in: Circle())
            .modifier(GFlatGround())
    }
}

public struct GComposerButton: View {
    let symbol: String
    let title: String
    let size: CGFloat
    let glyph: CGFloat
    let tint: AnyShapeStyle
    let action: () -> Void

    public init(_ symbol: String, title: String, size: CGFloat, glyph: CGFloat = 18, tint: some ShapeStyle = .gInk, action: @escaping () -> Void) {
        self.symbol = symbol
        self.title = title
        self.size = size
        self.glyph = glyph
        self.tint = AnyShapeStyle(tint)
        self.action = action
    }

    public var body: some View {
        Button(action: action) { GComposerFace(symbol, size: size, glyph: glyph, tint: tint) }
            .buttonStyle(.plain)
            .accessibilityLabel(title)
    }
}

public struct GQuietButton: View {
    let symbol: String
    let title: String
    let size: CGFloat
    let action: () -> Void
    @State private var hovering = false

    public init(_ symbol: String, title: String, size: CGFloat = 40, action: @escaping () -> Void) {
        self.symbol = symbol
        self.title = title
        self.size = size
        self.action = action
    }

    public var body: some View {
        Button(action: action) {
            GSymbolDisc(symbol, size: size, font: GFont.body, ink: .gInk2, ground: hovering ? GColor.rowHover : .clear, radius: GRadius.sm)
                .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .onHover { hovering = $0 }
        .gPointer()
        .help(title)
        .accessibilityLabel(title)
    }
}

public struct GGlassDiscStyle: ButtonStyle {
    let size: CGFloat

    public init(size: CGFloat = 44) { self.size = size }

    public func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .labelStyle(.iconOnly)
            .font(.system(size: 17, weight: .regular))
            .foregroundStyle(.gInk)
            .frame(width: size, height: size)
            .contentShape(Circle())
            .gControlGlass(in: Circle())
            .opacity(configuration.isPressed ? 0.7 : 1)
    }
}

public struct GFadeStyle: ButtonStyle {
    public init() {}

    public func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .opacity(configuration.isPressed ? 0.55 : 1)
            .animation(.easeOut(duration: 0.12), value: configuration.isPressed)
    }
}
#endif
