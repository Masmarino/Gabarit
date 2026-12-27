#if canImport(SwiftUI)
import SwiftUI

public struct GSidebarRow: View {
    let title: String
    let symbol: String
    let selected: Bool
    var warns: Bool
    var detail: String?
    @State private var hovering = false
    @Environment(\.gPointerPreview) private var preview
    @Environment(\.gButtonPressed) private var buttonPressed

    @Environment(\.isEnabled) private var isEnabled

    #if os(macOS)
    public static let height: CGFloat = 28
    public static var text: Color { GColor.textSecondary }
    #else
    public static let height: CGFloat = 40
    public static var text: Color { GColor.textPrimary }
    #endif
    public static var hoverFill: Color { GColor.rowHover }
    public static var selectedFill: Color {
        guard let accent = GTheme.current.accent else { return GColor.selectedFill }
        return Color(GColorPair(light: accent.opacity(GAccentRule.selected(.light)), dark: accent.opacity(GAccentRule.selected(.dark))))
    }

    public init(title: String, symbol: String, selected: Bool, warns: Bool = false, detail: String? = nil) {
        self.title = title
        self.symbol = symbol
        self.selected = selected
        self.warns = warns
        self.detail = detail
    }

    private var lit: Bool { isEnabled && (hovering || preview != nil) }
    private var pressed: Bool { isEnabled && (buttonPressed || preview == .pressed) }

    public var body: some View {
        HStack(spacing: 10) {
            GSidebarIcon(symbol: symbol, selected: selected)
            Text(title)
                .font(GFont.body.weight(selected ? .semibold : .regular))
                .foregroundStyle(selected ? AnyShapeStyle(.gInk) : AnyShapeStyle(Self.text))
                .lineLimit(1)
            Spacer(minLength: 4)
            if let detail {
                Text(detail).font(GFont.callout.monospacedDigit())
                    .foregroundStyle(.gInk2)
            }
            if warns { Circle().fill(GColor.warning).frame(width: 6, height: 6).accessibilityLabel(gText("Needs attention")) }
        }
        .padding(.horizontal, 10)
        .frame(minHeight: GSidebarRow.height)
        .contentShape(Rectangle())
        .gTouchTarget(height: GSidebarRow.height)
        .background {
            if selected {
                Color.clear.gGlass(.thick, in: RoundedRectangle(cornerRadius: GRadius.row, style: .continuous))
            }
            RoundedRectangle(cornerRadius: GRadius.row, style: .continuous)
                .fill(selected ? Color.clear : (lit && !pressed ? Self.hoverFill : Color.clear))
                .overlay { if pressed { RoundedRectangle(cornerRadius: GRadius.row, style: .continuous).fill(GColor.press) } }
        }
        .gPressScale(pressed, to: 0.99)
        .gDimmedWhenDisabled()
        .onHover { hovering = $0 }
        .gPointer()
        .animation(GAnimation.hover, value: hovering)
        .animation(GAnimation.press, value: pressed)
        .accessibilityElement(children: .combine)
        .accessibilityAddTraits(selected ? .isSelected : [])
    }
}

public struct GSidebarIcon: View {
    let symbol: String
    var selected: Bool
    #if os(macOS)
    public static let glyph = CGSize(width: 18, height: 15)
    #else
    public static let glyph = CGSize(width: 20, height: 17)
    #endif

    public init(symbol: String, selected: Bool = false) {
        self.symbol = symbol
        self.selected = selected
    }

    public var body: some View {
        Image(systemName: symbol.hasSuffix(".fill") ? String(symbol.dropLast(5)) : symbol)
            .resizable()
            .symbolRenderingMode(.monochrome)
            .scaledToFit()
            .symbolVariant(.none)
            .fontWeight(selected ? .semibold : .regular)
            .frame(maxWidth: Self.glyph.width, maxHeight: Self.glyph.height)
            .frame(width: Self.glyph.width + 2, height: Self.glyph.width + 2)
            .foregroundStyle(selected ? AnyShapeStyle(.gAccent) : AnyShapeStyle(GColor.textDiscret))
            .accessibilityHidden(true)
    }
}

public struct GSidebarLabelStyle: LabelStyle {
    public init() {}

    public func makeBody(configuration: Configuration) -> some View {
        HStack(spacing: 10) {
            configuration.icon.font(.system(size: 13)).frame(width: 20)
            configuration.title.lineLimit(1)
            Spacer(minLength: 0)
        }
        .padding(.horizontal, 10)
        .frame(minHeight: GSidebarRow.height)
        .contentShape(Rectangle())
    }
}
#endif
