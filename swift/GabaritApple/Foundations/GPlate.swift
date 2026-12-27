#if canImport(SwiftUI)
import SwiftUI

public extension View {
    func gPlate(_ ground: some ShapeStyle = GColor.track, radius: CGFloat = GRadius.lg) -> some View {
        background(ground, in: RoundedRectangle(cornerRadius: radius, style: .continuous))
    }

    func gOutline(_ line: some ShapeStyle = GColor.hairline, radius: CGFloat = GRadius.lg, width: CGFloat = 1) -> some View {
        overlay { RoundedRectangle(cornerRadius: radius, style: .continuous).strokeBorder(line, lineWidth: width) }
    }

    func gRoundOutline(_ line: some ShapeStyle, width: CGFloat) -> some View {
        overlay { Circle().strokeBorder(line, lineWidth: width) }
    }

    func gRoundPlate(_ ground: some ShapeStyle, inset: CGFloat) -> some View {
        padding(inset).background(ground, in: Circle())
    }

    func gPill(_ ground: some ShapeStyle, insets: CGSize = .zero) -> some View {
        padding(.horizontal, insets.width).padding(.vertical, insets.height).background(ground, in: GControlShape())
    }

    func gOutlinedCard(radius: CGFloat = GRadius.lg, clips: Bool = false) -> some View {
        modifier(GOutlinedCard(radius: radius, clips: clips))
    }

    func gPictureFrame(radius: CGFloat = GRadius.lg, line: some ShapeStyle = GColor.hairline, width: CGFloat = 1) -> some View {
        clipShape(RoundedRectangle(cornerRadius: radius, style: .continuous)).gOutline(line, radius: radius, width: width)
    }

    func gSelectionRing(_ isSelected: Bool, _ color: Color = GColor.accent, radius: CGFloat, width: CGFloat = 2, outset: CGFloat = 3) -> some View {
        overlay {
            if isSelected {
                RoundedRectangle(cornerRadius: radius, style: .continuous).strokeBorder(color, lineWidth: width).padding(-outset)
            }
        }
    }

    func gSpeakingRing(_ isSpeaking: Bool, width: CGFloat = 3, outset: CGFloat = 5) -> some View {
        overlay { Circle().strokeBorder(GPalette.patina400, lineWidth: width).padding(-outset).opacity(isSpeaking ? 1 : 0) }
    }

    func gIconShadow() -> some View { shadow(color: .black.opacity(0.18), radius: 8, y: 4) }

    func gLifted(_ isLifted: Bool) -> some View {
        shadow(color: .black.opacity(isLifted ? 0.18 : 0), radius: 14, y: 6)
    }

    func gFadeDown(from start: CGFloat, isOn: Bool = true) -> some View {
        mask(LinearGradient(stops: [.init(color: .black, location: isOn ? start : 1), .init(color: isOn ? .clear : .black, location: 1)],
                            startPoint: .top, endPoint: .bottom))
    }

    func gScrollFade(top: Bool, bottom: Bool, height: CGFloat, length: CGFloat = 36) -> some View {
        mask {
            let fade = min(0.5, length / max(1, height))
            LinearGradient(stops: [.init(color: .black.opacity(top ? 0 : 1), location: 0), .init(color: .black, location: fade),
                                   .init(color: .black, location: 1 - fade),
                                   .init(color: .black.opacity(bottom ? 0 : 1), location: 1)],
                           startPoint: .top, endPoint: .bottom)
        }
    }
}

private struct GOutlinedCard: ViewModifier {
    let radius: CGFloat
    let clips: Bool

    @ViewBuilder func body(content: Content) -> some View {
        let shape = RoundedRectangle(cornerRadius: radius, style: .continuous)
        if clips {
            content.clipShape(shape).gCardDepth(shape).overlay { shape.strokeBorder(GColor.hairline, lineWidth: 1) }
        } else {
            content.gCardDepth(shape).overlay { shape.strokeBorder(GColor.hairline, lineWidth: 1) }
        }
    }
}

public extension LinearGradient {
    static func gVertical(_ top: Color, _ bottom: Color) -> LinearGradient {
        LinearGradient(colors: [top, bottom], startPoint: .top, endPoint: .bottom)
    }

    static func gDiagonal(_ start: Color, _ end: Color) -> LinearGradient {
        LinearGradient(colors: [start, end], startPoint: .topLeading, endPoint: .bottomTrailing)
    }

    static func gGlassEdge(_ top: Double) -> LinearGradient {
        LinearGradient(stops: [.init(color: .white.opacity(top), location: 0),
                               .init(color: .white.opacity(0), location: 0.22),
                               .init(color: .white.opacity(0), location: 0.78),
                               .init(color: .white.opacity(top / 3), location: 1)],
                       startPoint: .top, endPoint: .bottom)
    }
}
#endif
