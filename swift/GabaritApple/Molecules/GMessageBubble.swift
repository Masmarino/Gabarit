#if canImport(SwiftUI)
import SwiftUI

public struct GMessageBubble<Content: View>: View {
    let own: Color?
    let shape: UnevenRoundedRectangle
    let isMention: Bool
    let outlined: Bool
    let insets: CGSize
    let content: Content

    public init(own: Color?, shape: UnevenRoundedRectangle, isMention: Bool = false, outlined: Bool = false,
                insets: CGSize = CGSize(width: 14, height: 9), @ViewBuilder content: () -> Content) {
        self.own = own
        self.shape = shape
        self.isMention = isMention
        self.outlined = outlined
        self.insets = insets
        self.content = content()
    }

    public var body: some View {
        content
            .foregroundStyle(own != nil ? Color.white : GColor.textPrimary)
            .padding(.horizontal, insets.width).padding(.vertical, insets.height)
            .gMessageGround(own: own, tint: isMention ? GColor.accent : nil, in: shape)
            .overlay { if isMention, outlined { shape.strokeBorder(GColor.accent.opacity(0.55), lineWidth: 1.5) } }
    }
}

public struct GDeletedBubble: View {
    let title: String

    public init(_ title: String) { self.title = title }

    public var body: some View {
        Text(title).italic().foregroundStyle(.gInk2)
            .padding(.horizontal, 14).padding(.vertical, 8)
            .background(RoundedRectangle(cornerRadius: GRadius.glass, style: .continuous)
                .strokeBorder(Color.secondary.opacity(0.4), style: StrokeStyle(lineWidth: 1, dash: [4, 3])))
    }
}

public struct GPromptBubble: View {
    let text: String

    public init(_ text: String) { self.text = text }

    public var body: some View {
        Text(text)
            .foregroundStyle(GColor.onPrimary)
            .textSelection(.enabled)
            .padding(.horizontal, 13)
            .padding(.vertical, 8)
            .background { UnevenRoundedRectangle.gBubble(own: true, radius: GRadius.lg).fill(GColor.primary) }
    }
}

public struct GChatNotice: View {
    let text: String
    let tint: Color

    public init(_ text: String, tint: Color = GTone.warning.base) {
        self.text = text
        self.tint = tint
    }

    public var body: some View {
        Text(text)
            .font(GFont.caption)
            .foregroundStyle(tint)
            .multilineTextAlignment(.center)
            .padding(.horizontal, 12)
            .padding(.vertical, 5)
            .background(GControlShape().fill(tint.opacity(0.08)))
            .overlay(GControlShape().strokeBorder(tint.opacity(0.22), lineWidth: 0.6))
    }
}

public struct GMediaCaption: View {
    let text: String

    public init(_ text: String) { self.text = text }

    public var body: some View {
        Text(text).font(GFont.body).foregroundStyle(.white).multilineTextAlignment(.center)
            .padding(.horizontal, 14).padding(.vertical, 8)
            .gPlate(Color.black.opacity(0.45), radius: 12)
    }
}

public extension View {
    func gOverMediaField() -> some View {
        padding(.horizontal, 16).frame(height: 44)
            .overlay { GControlShape().strokeBorder(.white.opacity(0.6), lineWidth: 1) }
    }

    func gMapCard(radius: CGFloat = GRadius.glass) -> some View {
        gOutlinedCard(radius: radius, clips: true).gBubbleRim(RoundedRectangle(cornerRadius: radius, style: .continuous))
    }

    func gMapPin() -> some View {
        gRoundOutline(Color.white, width: 3).shadow(color: .black.opacity(0.25), radius: 4, y: 2)
    }
}
#endif
