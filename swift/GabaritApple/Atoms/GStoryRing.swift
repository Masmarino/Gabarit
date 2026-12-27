#if canImport(SwiftUI)
import SwiftUI

public struct GStoryRing<Photo: View>: View {
    let isFresh: Bool?
    let size: CGFloat
    let isBusy: Bool
    let photo: (CGFloat) -> Photo

    public init(isFresh: Bool?, size: CGFloat = 62, isBusy: Bool = false, @ViewBuilder photo: @escaping (CGFloat) -> Photo) {
        self.isFresh = isFresh
        self.size = size
        self.isBusy = isBusy
        self.photo = photo
    }

    public var body: some View {
        photo(size - 8)
            .padding(4)
            .overlay {
                switch isFresh {
                case true?:
                    Circle().strokeBorder(AngularGradient(colors: [GColor.accent, GTone.warning.base, GColor.accent], center: .center), lineWidth: 3)
                case false?:
                    Circle().strokeBorder(GColor.textDiscret.opacity(0.5), lineWidth: 2)
                case nil:
                    EmptyView()
                }
            }
            .overlay {
                if isBusy { ProgressView().tint(.white).frame(width: size, height: size).background(.black.opacity(0.35), in: Circle()) }
            }
            .frame(width: size, height: size)
    }
}

struct GDashedRing: View {
    let symbol: String
    let isDashed: Bool

    init(_ symbol: String, isDashed: Bool = true) {
        self.symbol = symbol
        self.isDashed = isDashed
    }

    var body: some View {
        ZStack {
            Circle().strokeBorder(style: StrokeStyle(lineWidth: 2, dash: isDashed ? [3, 2.5] : []))
            Image(systemName: symbol).font(.system(size: 11, weight: .bold))
        }
        .frame(width: 26, height: 26)
    }
}
#endif
