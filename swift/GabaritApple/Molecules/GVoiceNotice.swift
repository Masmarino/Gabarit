#if canImport(SwiftUI)
import SwiftUI

public struct GVoiceNotice: View {
    let text: String
    let symbol: String
    let closeTitle: String
    let onClose: () -> Void

    public init(_ text: String, symbol: String, closeTitle: String, onClose: @escaping () -> Void) {
        self.text = text
        self.symbol = symbol
        self.closeTitle = closeTitle
        self.onClose = onClose
    }

    public var body: some View {
        HStack(spacing: 10) {
            Image(systemName: symbol).foregroundStyle(GPalette.amber400)
            Text(text).font(GFont.caption).foregroundStyle(GPalette.graphite100).fixedSize(horizontal: false, vertical: true)
            Spacer(minLength: 0)
            Button(action: onClose) { Image(systemName: "xmark").font(GFont.caption.weight(.bold)).foregroundStyle(GPalette.graphite400) }
                .buttonStyle(.plain)
                .accessibilityLabel(closeTitle)
        }
        .padding(.horizontal, 14).padding(.vertical, 10)
        .gPlate(GPalette.graphite850, radius: GRadius.md)
        .gOutline(GPalette.amber400.opacity(0.4), radius: GRadius.md)
    }
}

public struct GVoiceEcho<Glyph: View>: View {
    let text: String
    let glyph: Glyph

    public init(_ text: String, @ViewBuilder glyph: () -> Glyph) {
        self.text = text
        self.glyph = glyph()
    }

    public var body: some View {
        HStack(spacing: 8) {
            glyph
            Text(text).font(GFont.caption.weight(.semibold)).foregroundStyle(GPalette.graphite100).lineLimit(1)
        }
        .padding(.horizontal, 12).padding(.vertical, 7)
        .background(GPalette.graphite850, in: GControlShape())
        .overlay { GControlShape().strokeBorder(GPalette.graphite700, lineWidth: 1) }
    }
}

public struct GVoiceJoinStyle: ButtonStyle {
    public init() {}

    public func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .font(GFont.body.weight(.semibold))
            .foregroundStyle(.white)
            .padding(.horizontal, 18)
            .frame(minHeight: 46)
            .gPlate(GPalette.patina600.opacity(configuration.isPressed ? 0.8 : 1), radius: GRadius.md)
    }
}

public struct GVoiceActionFace: View {
    let title: String
    let symbol: String
    let isDanger: Bool

    public init(_ title: String, symbol: String, isDanger: Bool = false) {
        self.title = title
        self.symbol = symbol
        self.isDanger = isDanger
    }

    public var body: some View {
        Label(title, systemImage: symbol)
            .font(GFont.callout.weight(.semibold)).foregroundStyle(.white)
            .frame(maxWidth: .infinity).padding(.vertical, 10)
            .gPlate(isDanger ? GPalette.red600 : GPalette.patina600, radius: GRadius.md)
    }
}
#endif
