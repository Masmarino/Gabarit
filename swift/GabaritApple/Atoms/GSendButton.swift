#if canImport(SwiftUI)
import SwiftUI

public struct GSendButton: View {
    let title: String
    let symbol: String
    let size: CGFloat
    let color: Color
    let action: () -> Void
    @Environment(\.gControlFace) private var face

    public init(_ title: String, symbol: String = "arrow.up", size: CGFloat = 44, color: Color = GColor.accent, action: @escaping () -> Void) {
        self.title = title
        self.symbol = symbol
        self.size = size
        self.color = color
        self.action = action
    }

    public var body: some View {
        Button(action: action) {
            Image(systemName: symbol).font(.system(size: 17, weight: .bold)).foregroundStyle(.white)
                .frame(width: size, height: size)
                .modifier(GSendGround(face: face, color: color))
        }
        .buttonStyle(.plain)
        .accessibilityLabel(title)
    }
}

private struct GSendGround: ViewModifier {
    let face: GControlFace
    let color: Color

    func body(content: Content) -> some View {
        switch face {
        case .glass: content.gOwnGround(Circle(), color: color)
        case .flat: content.gLiquidControl(prominent: .accent)
        }
    }
}

public struct GRecordDisc: View {
    let isRecording: Bool
    let size: CGFloat
    @Environment(\.gControlFace) private var face

    public init(isRecording: Bool, size: CGFloat = 44) {
        self.isRecording = isRecording
        self.size = size
    }

    public var body: some View {
        Image(systemName: isRecording ? "stop.fill" : "mic").font(.system(size: 18, weight: .semibold))
            .foregroundStyle(ink)
            .frame(width: size, height: size)
            .background { if isRecording, face == .glass { Circle().fill(Color.red) } }
            .gControlGlass(in: Circle(), interactive: false, prominent: isRecording ? .danger : .ink)
            .scaleEffect(isRecording ? 1.12 : 1)
            .animation(.spring(response: 0.3), value: isRecording)
            .contentShape(Circle())
    }

    private var ink: AnyShapeStyle {
        switch face {
        case .glass: isRecording ? AnyShapeStyle(Color.white) : AnyShapeStyle(.gInk)
        case .flat: AnyShapeStyle(GOnProminent(isRecording ? .danger : .ink))
        }
    }
}

public struct GPlayDisc: View {
    let isPlaying: Bool
    let isLoading: Bool
    let hasFailed: Bool
    let size: CGFloat
    let ink: Color
    let ground: Color

    public init(isPlaying: Bool, isLoading: Bool = false, hasFailed: Bool = false, size: CGFloat = 36, ink: Color, ground: Color) {
        self.isPlaying = isPlaying
        self.isLoading = isLoading
        self.hasFailed = hasFailed
        self.size = size
        self.ink = ink
        self.ground = ground
    }

    public var body: some View {
        ZStack {
            Circle().fill(ground)
            if isLoading {
                ProgressView().tint(ink)
            } else {
                Image(systemName: hasFailed ? "exclamationmark" : isPlaying ? "pause.fill" : "play.fill").font(.system(size: 15, weight: .bold))
            }
        }
        .frame(width: size, height: size)
    }
}

public struct GSpeedChip: View {
    let text: String
    let ink: Color
    let description: String
    let action: () -> Void

    public init(_ text: String, ink: Color, description: String, action: @escaping () -> Void) {
        self.text = text
        self.ink = ink
        self.description = description
        self.action = action
    }

    public var body: some View {
        Button(action: action) {
            Text(text).font(GFont.caption2.weight(.bold).monospacedDigit())
                .padding(.horizontal, 6).padding(.vertical, 3)
                .background(ink.opacity(0.15), in: GControlShape())
        }
        .buttonStyle(.plain)
        .accessibilityLabel(description)
    }
}

public struct GInkSendFace: View {
    let symbol: String
    let isOn: Bool

    public init(_ symbol: String = "arrow.up", isOn: Bool) {
        self.symbol = symbol
        self.isOn = isOn
    }

    public var body: some View {
        Image(systemName: symbol)
            .font(.system(size: 15, weight: .semibold))
            .foregroundStyle(isOn ? GColor.onPrimary : GColor.textDiscret)
            .frame(width: 36, height: 36)
            .gPlate(isOn ? GColor.primary : .clear, radius: GRadius.md)
    }
}
#endif
