#if canImport(SwiftUI)
import SwiftUI

public struct GCallDisc: View {
    let symbol: String
    let title: String
    let isOn: Bool
    let isEnabled: Bool
    let isDanger: Bool
    let action: () -> Void

    public init(_ symbol: String, title: String, isOn: Bool, isEnabled: Bool = true, isDanger: Bool = false, action: @escaping () -> Void) {
        self.symbol = symbol
        self.title = title
        self.isOn = isOn
        self.isEnabled = isEnabled
        self.isDanger = isDanger
        self.action = action
    }

    public var body: some View {
        Button(action: action) {
            GSymbolDisc(symbol, size: 52, font: .system(size: 18, weight: .semibold),
                        ink: isDanger ? .white : isOn ? GPalette.graphite950 : GPalette.graphite100,
                        ground: isDanger ? GPalette.red600 : isOn ? GPalette.graphite100 : GPalette.graphite850)
                .contentShape(Circle())
        }
        .buttonStyle(.plain)
        .disabled(!isEnabled)
        .opacity(isEnabled ? 1 : 0.4)
        .accessibilityLabel(title)
        .help(title)
    }
}

public struct GCallLine<Action: View>: View {
    let title: String
    let detail: String
    let symbol: String
    let isMissed: Bool
    let action: Action

    public init(_ title: String, detail: String, symbol: String, isMissed: Bool = false, @ViewBuilder action: () -> Action = { EmptyView() }) {
        self.title = title
        self.detail = detail
        self.symbol = symbol
        self.isMissed = isMissed
        self.action = action()
    }

    public var body: some View {
        HStack(spacing: 10) {
            Image(systemName: symbol)
                .font(.system(size: 13, weight: .semibold))
                .foregroundStyle(isMissed ? GTone.error.base : GColor.textSecondary)
            VStack(alignment: .leading, spacing: 1) {
                Text(title).font(GFont.caption.weight(.semibold))
                    .foregroundStyle(isMissed ? GTone.error.base : GColor.textPrimary)
                Text(detail)
                    .font(GFont.caption2)
                    .foregroundStyle(GColor.textSecondary)
            }
            action
                .font(GFont.caption.weight(.semibold))
                .buttonStyle(.plain)
                .foregroundStyle(GPalette.rust400)
        }
        .padding(.horizontal, 14)
        .padding(.vertical, 8)
        .background(GControlShape().fill(GColor.surface))
        .overlay { GControlShape().strokeBorder(GColor.hairline) }
        .frame(maxWidth: .infinity)
        .padding(.vertical, 6)
        .accessibilityElement(children: .combine)
    }
}

public struct GCallNotice: View {
    let text: String
    let ground: Color

    public init(_ text: String, ground: Color = GPalette.graphite850) {
        self.text = text
        self.ground = ground
    }

    public var body: some View {
        Text(text).font(GFont.caption).foregroundStyle(GPalette.graphite100)
            .padding(.horizontal, 12).padding(.vertical, 6)
            .background(GControlShape().fill(ground))
    }
}

public struct GCallTile<Picture: View>: View {
    let name: String?
    let isMuted: Bool
    let picture: Picture

    public init(name: String?, isMuted: Bool = false, @ViewBuilder picture: () -> Picture) {
        self.name = name
        self.isMuted = isMuted
        self.picture = picture()
    }

    public var body: some View {
        ZStack(alignment: .bottomLeading) {
            picture
            if let name { GMediaLabel(name, symbol: isMuted ? "mic.slash.fill" : nil).padding(10) }
        }
        .clipped()
    }
}

public struct GCallLetter: View {
    let letter: String

    public init(_ letter: String) { self.letter = letter }

    public var body: some View {
        ZStack {
            GPalette.graphite850
            Text(letter).font(.system(size: 44, weight: .semibold)).foregroundStyle(GPalette.graphite300)
                .frame(width: 88, height: 88)
        }
    }
}

public struct GCallPortrait<Photo: View>: View {
    let size: CGFloat
    let isRinging: Bool
    let isSpeaking: Bool
    let photo: Photo
    @State private var wave = false

    public init(size: CGFloat, isRinging: Bool = false, isSpeaking: Bool = false, @ViewBuilder photo: () -> Photo) {
        self.size = size
        self.isRinging = isRinging
        self.isSpeaking = isSpeaking
        self.photo = photo()
    }

    public var body: some View {
        ZStack {
            if isRinging || isSpeaking {
                ForEach(0..<2) { ring in
                    Circle().strokeBorder(GPalette.graphite100.opacity(0.18), lineWidth: 2)
                        .frame(width: size, height: size)
                        .scaleEffect(wave ? 1.45 + CGFloat(ring) * 0.25 : 1)
                        .opacity(wave ? 0 : 0.8)
                }
            }
            photo
                .frame(width: size, height: size)
                .clipShape(Circle())
                .gRoundOutline(GTone.success.base, width: isSpeaking ? 3 : 0)
        }
        .frame(width: size * 1.6, height: size * 1.6)
        .onAppear {
            withAnimation(.easeOut(duration: 1.6).repeatForever(autoreverses: false)) { wave = true }
        }
    }
}

public struct GCallBackdrop: View {
    let color: Color

    public init(_ color: Color) { self.color = color }

    public var body: some View {
        LinearGradient(colors: [color.opacity(0.35), GPalette.graphite1000], startPoint: .top, endPoint: .center)
            .ignoresSafeArea()
    }
}

public struct GCallBar<Controls: View>: View {
    let spacing: CGFloat
    let controls: Controls

    public init(spacing: CGFloat = 6, @ViewBuilder controls: () -> Controls) {
        self.spacing = spacing
        self.controls = controls()
    }

    public var body: some View {
        HStack(spacing: spacing) { controls }
            .padding(.horizontal, 16)
            .padding(.vertical, 16)
            .gPlate(GPalette.graphite850.opacity(0.92), radius: 28)
    }
}
#endif
