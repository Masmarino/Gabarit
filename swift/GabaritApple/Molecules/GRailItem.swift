#if canImport(SwiftUI)
import SwiftUI

public struct GRailItem: View {
    let title: String
    var systemImage: String?
    var image: String?
    let current: Bool
    var badge: Int
    let action: () -> Void

    public init(title: String, systemImage: String? = nil, image: String? = nil, current: Bool, badge: Int = 0,
                action: @escaping () -> Void) {
        self.title = title
        self.systemImage = systemImage
        self.image = image
        self.current = current
        self.badge = badge
        self.action = action
    }

    public var body: some View {
        Button(action: action) {
            GLive { hovering, pressed in item(hovering: hovering, pressed: pressed) }
        }
        .buttonStyle(GLiveStyle())
        .gDimmedWhenDisabled()
        .accessibilityLabel(title)
        .accessibilityValue(badge > 0 ? GUnreadBadge.text(badge) : "")
        .accessibilityAddTraits(current ? .isSelected : [])
    }

    private func item(hovering: Bool, pressed: Bool) -> some View {
        let shape = RoundedRectangle(cornerRadius: GRadius.row, style: .continuous)
        return VStack(spacing: 3) {
            icon
                .foregroundStyle(current ? AnyShapeStyle(.gAccent) : AnyShapeStyle(hovering ? .gInk : .gInk2))
                .frame(height: 22)
                .overlay(alignment: .topTrailing) {
                    if badge > 0 {
                        Text(GUnreadBadge.text(badge))
                            .font(GFont.caption2.weight(.semibold).monospacedDigit())
                            .foregroundStyle(.gOnAccent)
                            .padding(.horizontal, 4).padding(.vertical, 1)
                            .background(.gAccent, in: .capsule)
                            .fixedSize()
                            .offset(x: 14, y: -6)
                    }
                }
            Text(title).font(GFont.caption2.weight(current ? .semibold : .medium)).lineLimit(1).minimumScaleFactor(0.8)
                .foregroundStyle(current || hovering ? AnyShapeStyle(.gInk) : AnyShapeStyle(.gInk2))
        }
        .frame(maxWidth: .infinity, minHeight: 52)
        .background {
            if current {
                Color.clear.gLiquidGlass(in: shape, interactive: false)
            } else {
                shape.fill(pressed ? GColor.press : (hovering ? GColor.rowHover : .clear))
            }
        }
        .gPressScale(pressed)
        .contentShape(Rectangle())
    }

    @ViewBuilder private var icon: some View {
        if let image {
            Image(image).renderingMode(.template).resizable().scaledToFit().frame(width: 22, height: 22)
        } else if let systemImage {
            Image(systemName: systemImage).font(.system(size: 17, weight: current ? .semibold : .regular))
        }
    }
}

/// A small icon at the bottom of the rail, two per row: a page without a label, or a switch.
public struct GRailTool: View {
    let title: String
    let symbol: String
    let current: Bool
    let action: () -> Void

    public init(_ title: String, symbol: String, current: Bool, action: @escaping () -> Void) {
        self.title = title
        self.symbol = symbol
        self.current = current
        self.action = action
    }

    public var body: some View {
        Button(action: action) {
            GLive { hovering, pressed in
                Image(systemName: symbol).font(.system(size: 14))
                    .foregroundStyle(current ? AnyShapeStyle(.gAccentText) : hovering ? AnyShapeStyle(.gInk) : AnyShapeStyle(.gInk2))
                    .frame(maxWidth: .infinity, minHeight: 36)
                    .background(pressed ? GColor.press : current ? GColor.track : hovering ? GColor.rowHover : .clear,
                                in: .rect(cornerRadius: GRadius.row, style: .continuous))
                    .contentShape(Rectangle())
            }
        }
        .buttonStyle(GLiveStyle())
        .help(title)
        .accessibilityLabel(title)
        .accessibilityAddTraits(current ? .isSelected : [])
    }
}
#endif
