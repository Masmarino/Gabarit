#if canImport(SwiftUI)
import SwiftUI

public struct GSidebarRow: View {
    let title: String
    let symbol: String
    let selected: Bool
    var warns: Bool
    var detail: String?
    var tint: Color?
    var leading: AnyView?
    @State private var hovering = false
    @Environment(\.gPointerPreview) private var preview
    @Environment(\.gButtonPressed) private var buttonPressed

    @Environment(\.isEnabled) private var isEnabled
    @Environment(\.gControlFace) private var face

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

    public init(title: String, symbol: String, selected: Bool, warns: Bool = false, detail: String? = nil, tint: Color? = nil,
                leading: AnyView? = nil) {
        self.title = title
        self.symbol = symbol
        self.selected = selected
        self.warns = warns
        self.detail = detail
        self.tint = tint
        self.leading = leading
    }

    private var lit: Bool { isEnabled && (hovering || preview != nil) }
    private var pressed: Bool { isEnabled && (buttonPressed || preview == .pressed) }

    public var body: some View {
        HStack(spacing: 10) {
            if let leading {
                leading.frame(width: GSidebarIcon.glyph.width + 2, height: GSidebarIcon.glyph.width + 2)
            } else {
                GSidebarIcon(symbol: symbol, selected: selected, tint: tint)
            }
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
            if selected && face == .glass {
                Color.clear.gGlass(.thick, in: RoundedRectangle(cornerRadius: GRadius.row, style: .continuous))
            }
            RoundedRectangle(cornerRadius: GRadius.row, style: .continuous)
                .fill(selected ? (face == .flat ? GColor.track : Color.clear) : (lit && !pressed ? Self.hoverFill : Color.clear))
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
    var tint: Color?
    #if os(macOS)
    public static let glyph = CGSize(width: 18, height: 15)
    #else
    public static let glyph = CGSize(width: 20, height: 17)
    #endif

    public init(symbol: String, selected: Bool = false, tint: Color? = nil) {
        self.symbol = symbol
        self.tint = tint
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
            .foregroundStyle(tint.map(AnyShapeStyle.init) ?? (selected ? AnyShapeStyle(.gAccent) : AnyShapeStyle(GColor.textDiscret)))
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
