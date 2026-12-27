#if canImport(SwiftUI)
import SwiftUI

public struct GCover<Artwork: View>: View {
    let size: CGFloat
    let symbol: String
    let isRound: Bool
    let artwork: Artwork?

    public init(size: CGFloat, symbol: String = "music.note", isRound: Bool = false, artwork: Artwork?) {
        self.size = size
        self.symbol = symbol
        self.isRound = isRound
        self.artwork = artwork
    }

    public var body: some View {
        Group {
            if let artwork {
                artwork
            } else {
                Image(systemName: symbol).font(.system(size: size * 0.35)).foregroundStyle(.gAccentText)
                    .frame(width: size, height: size).background(GColor.surface)
            }
        }
        .frame(width: size, height: size)
        .clipShape(RoundedRectangle(cornerRadius: isRound ? size / 2 : size * 0.1, style: .continuous))
    }
}

public struct GRankDisc: View {
    let rank: Int

    public init(_ rank: Int) { self.rank = rank }

    public var body: some View {
        Text("\(rank)").font(GFont.caption2.weight(.bold)).foregroundStyle(.white)
            .frame(width: 18, height: 18).background(Circle().fill(.black.opacity(0.6)))
    }
}

public struct GMediaToggleFace: View {
    let symbol: String
    let isOn: Bool

    public init(_ symbol: String, isOn: Bool) {
        self.symbol = symbol
        self.isOn = isOn
    }

    public var body: some View {
        Image(systemName: symbol).font(GFont.title3.weight(isOn ? .semibold : .regular))
            .foregroundStyle(isOn ? .white : .white.opacity(0.6))
            .frame(width: 40, height: 34)
            .gMediaPatch(isOn)
    }
}

public extension View {
    func gCoverShadow() -> some View { shadow(color: .black.opacity(0.5), radius: 26, y: 14) }

    func gMediaPatch(_ isOn: Bool) -> some View { gPlate(Color.white.opacity(isOn ? 0.22 : 0), radius: 9) }
}
#endif
