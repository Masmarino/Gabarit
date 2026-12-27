#if canImport(SwiftUI)
import SwiftUI

public struct GVoiceTile<Ground: View, Photo: View, Caption: View>: View {
    let isSpeaking: Bool
    let isCompact: Bool
    let sharing: String?
    let ground: Ground
    let photo: Photo
    let caption: Caption

    public init(isSpeaking: Bool, isCompact: Bool = false, sharing: String? = nil, @ViewBuilder ground: () -> Ground,
                @ViewBuilder photo: () -> Photo, @ViewBuilder caption: () -> Caption) {
        self.isSpeaking = isSpeaking
        self.isCompact = isCompact
        self.sharing = sharing
        self.ground = ground()
        self.photo = photo()
        self.caption = caption()
    }

    public var body: some View {
        let shape = RoundedRectangle(cornerRadius: GRadius.lg, style: .continuous)
        ZStack {
            shape.fill(GPalette.graphite850)
            ground.clipShape(shape)
            photo
        }
        .aspectRatio(4 / 3, contentMode: .fit)
        .overlay(alignment: .topTrailing) {
            if let sharing {
                Image(systemName: "display").font(GFont.caption2.weight(.bold)).foregroundStyle(GPalette.graphite100)
                    .gRoundPlate(GPalette.graphite950.opacity(0.75), inset: 5).padding(isCompact ? 4 : 8)
                    .accessibilityLabel(sharing)
            }
        }
        .overlay(alignment: .bottomLeading) {
            HStack(spacing: 5) { caption }
                .font(isCompact ? GFont.caption2.weight(.semibold) : GFont.caption.weight(.semibold))
                .padding(.horizontal, isCompact ? 6 : 8).padding(.vertical, isCompact ? 2 : 4)
                .background(GPalette.graphite950.opacity(0.75), in: GControlShape())
                .padding(isCompact ? 4 : 8)
        }
        .overlay { shape.strokeBorder(GPalette.patina400, lineWidth: isSpeaking ? 3 : 0) }
        .overlay { shape.strokeBorder(GPalette.graphite700, lineWidth: isSpeaking ? 0 : 1) }
        .animation(.easeOut(duration: 0.15), value: isSpeaking)
    }
}

public struct GVoiceStage<Content: View>: View {
    let content: Content

    public init(@ViewBuilder content: () -> Content) { self.content = content() }

    public var body: some View {
        GCanvas(.black) { content }
            .frame(maxWidth: .infinity, maxHeight: .infinity)
            .contentShape(RoundedRectangle(cornerRadius: GRadius.lg, style: .continuous))
    }
}
#endif
