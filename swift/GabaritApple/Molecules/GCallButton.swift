#if canImport(SwiftUI)
import SwiftUI

public struct GCallButton: View {
    let symbol: String
    let title: String
    let tint: Color
    let size: CGFloat
    let action: () -> Void

    public init(_ symbol: String, title: String, tint: Color, size: CGFloat = 72, action: @escaping () -> Void) {
        self.symbol = symbol
        self.title = title
        self.tint = tint
        self.size = size
        self.action = action
    }

    public var body: some View {
        Button(action: action) {
            VStack(spacing: 8) {
                GSymbolDisc(symbol, size: size, font: .system(size: size * 0.38, weight: .semibold), ground: tint)
                Text(title).font(GFont.caption).foregroundStyle(GPalette.graphite300)
            }
        }
        .buttonStyle(.plain)
        .accessibilityLabel(title)
    }
}

public struct GCallToggleFace: View {
    public static let size: CGFloat = 52
    let symbol: String
    let title: String
    let isOn: Bool

    public init(_ symbol: String, title: String, isOn: Bool) {
        self.symbol = symbol
        self.title = title
        self.isOn = isOn
    }

    public var body: some View {
        VStack(spacing: 8) {
            GSymbolDisc(symbol, size: Self.size, font: .system(size: 21, weight: .semibold),
                        ink: isOn ? GPalette.graphite950 : GPalette.graphite100, ground: isOn ? GPalette.graphite100 : GPalette.graphite700)
            Text(title).font(GFont.caption2).foregroundStyle(GPalette.graphite300).lineLimit(1).minimumScaleFactor(0.7)
        }
        .frame(width: Self.size + 12)
    }
}

public struct GCallToggle: View {
    let symbol: String
    let title: String
    let isOn: Bool
    let action: () -> Void

    public init(_ symbol: String, title: String, isOn: Bool, action: @escaping () -> Void) {
        self.symbol = symbol
        self.title = title
        self.isOn = isOn
        self.action = action
    }

    public var body: some View {
        Button(action: action) { GCallToggleFace(symbol, title: title, isOn: isOn) }
            .buttonStyle(.plain)
            .accessibilityLabel(title)
            .accessibilityAddTraits(isOn ? .isSelected : [])
    }
}
#endif
