#if canImport(SwiftUI)
import SwiftUI

public struct GChannelRow<Leading: View, Trailing: View>: View {
    let title: String
    let isSelected: Bool
    let isUnread: Bool
    let isMuted: Bool
    let leading: Leading
    let trailing: Trailing
    @State private var hovering = false

    public init(_ title: String, isSelected: Bool, isUnread: Bool = false, isMuted: Bool = false, @ViewBuilder leading: () -> Leading,
                @ViewBuilder trailing: () -> Trailing = { EmptyView() }) {
        self.title = title
        self.isSelected = isSelected
        self.isUnread = isUnread
        self.isMuted = isMuted
        self.leading = leading()
        self.trailing = trailing()
    }

    public var body: some View {
        HStack(spacing: 10) {
            leading
            Text(title)
                .font(GFont.body.weight(isSelected || isUnread ? .semibold : .regular))
                .foregroundStyle(isSelected ? AnyShapeStyle(GColor.accentText) : isUnread ? AnyShapeStyle(.gInk) : AnyShapeStyle(.gInk2))
                .lineLimit(1)
            Spacer(minLength: 4)
            trailing
        }
        .padding(.horizontal, 10)
        .frame(height: GSidebarRow.height)
        .opacity(isMuted && !isSelected ? 0.55 : 1)
        .contentShape(Rectangle())
        .background { GRowGround(isSelected: isSelected, isHovered: hovering, hover: GColor.rowHover) }
        .overlay(alignment: .leading) { if isUnread && !isSelected { GUnreadMark().offset(x: -6) } }
        .onHover { hovering = $0 }
        .gPointer()
        .animation(.easeOut(duration: 0.12), value: hovering)
    }
}

public struct GGlassChannelRow<Trailing: View>: View {
    let title: String
    let symbol: String
    let isSelected: Bool
    let isUnread: Bool
    let isMuted: Bool
    let trailing: Trailing
    @State private var hovering = false
    @Environment(\.colorScheme) private var scheme

    private static var height: CGFloat { 38 }
    private static var target: CGFloat { 44 }

    public init(_ title: String, symbol: String, isSelected: Bool, isUnread: Bool = false, isMuted: Bool = false,
                @ViewBuilder trailing: () -> Trailing = { EmptyView() }) {
        self.title = title
        self.symbol = symbol
        self.isSelected = isSelected
        self.isUnread = isUnread
        self.isMuted = isMuted
        self.trailing = trailing()
    }

    public var body: some View {
        let shape = RoundedRectangle(cornerRadius: 9, style: .continuous)
        let strong = isSelected || isUnread
        HStack(spacing: 8) {
            Image(systemName: symbol)
                .font(.system(size: 16))
                .foregroundStyle(isSelected ? AnyShapeStyle(GColor.accent) : isUnread ? AnyShapeStyle(.gInk) : AnyShapeStyle(.gInk2))
                .frame(width: 20)
            Text(title)
                .font(GFont.body.weight(strong ? .semibold : .regular))
                .foregroundStyle(strong ? AnyShapeStyle(.gInk) : AnyShapeStyle(.gInk2))
                .lineLimit(1)
            Spacer(minLength: 4)
            trailing
        }
        .padding(.horizontal, 6)
        .frame(height: Self.height)
        .opacity(isMuted && !isSelected ? 0.55 : 1)
        .background {
            if isSelected {
                shape.fill(scheme == .dark ? Color.white.opacity(0.10) : GColor.hover)
            } else if hovering {
                shape.fill(scheme == .dark ? Color.white.opacity(0.05) : GColor.rowHover)
            }
        }
        .padding(.vertical, (Self.target - Self.height) / 2)
        .contentShape(Rectangle())
        .onHover { hovering = $0 }
        .gPointer()
    }
}
#endif
