#if os(iOS)
import SwiftUI

public struct GStackedTitle<Visual: View>: View {
    let title: String
    let detail: String?
    let detailColor: Color?
    let hint: String?
    let action: (() -> Void)?
    let visual: Visual

    public init(_ title: String, detail: String? = nil, detailColor: Color? = nil, hint: String? = nil, action: (() -> Void)? = nil,
                @ViewBuilder visual: () -> Visual) {
        self.title = title
        self.detail = detail
        self.detailColor = detailColor
        self.hint = hint
        self.action = action
        self.visual = visual()
    }

    public var body: some View {
        if let action {
            Button(action: action) { content }
                .buttonStyle(.plain)
                .accessibilityHint(hint ?? "")
        } else {
            content
        }
    }

    private var content: some View {
        HStack(spacing: 10) {
            visual
            VStack(alignment: .leading, spacing: 0) {
                Text(title).font(GFont.title3).foregroundStyle(.gInk).lineLimit(1)
                if let detail, !detail.isEmpty {
                    Text(detail).font(GFont.caption2).foregroundStyle(detailColor.map(AnyShapeStyle.init) ?? AnyShapeStyle(.gInk2)).lineLimit(1)
                        .contentTransition(.opacity)
                }
            }
            .animation(.easeInOut(duration: 0.2), value: detail)
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .padding(.horizontal, 6)
        .contentShape(Rectangle())
        .accessibilityElement(children: .combine)
        .accessibilityAddTraits(.isHeader)
    }
}

public extension View {
    func gFloatingHeader<Title: View, Actions: View>(actionsOnGlass: Bool = true, @ViewBuilder title: () -> Title,
                                                    @ViewBuilder actions: () -> Actions) -> some View {
        modifier(GFloatingHeader(title: title(), actions: actions(), hasActions: Actions.self != EmptyView.self, actionsOnGlass: actionsOnGlass))
    }

    func gFloatingHeader<Title: View>(@ViewBuilder title: () -> Title) -> some View {
        modifier(GFloatingHeader(title: title(), actions: EmptyView(), hasActions: false, actionsOnGlass: true))
    }
}

private struct GFloatingHeader<Title: View, Actions: View>: ViewModifier {
    let title: Title
    let actions: Actions
    let hasActions: Bool
    let actionsOnGlass: Bool
    @State private var screenWidth: CGFloat = 0
    @State private var actionsWidth: CGFloat = 0
    @State private var naturalWidth: CGFloat = 0

    private static var backPlace: CGFloat { 16 + 44 + 12 }
    private static var trailingMargin: CGFloat { 16 + 16 }

    private var room: CGFloat {
        guard screenWidth > 0 else { return 200 }
        let actions = actionsWidth > 0 ? actionsWidth + (actionsOnGlass ? 24 : 12) : 0
        return max(120, screenWidth - Self.backPlace - Self.trailingMargin - actions)
    }

    func body(content: Content) -> some View {
        content
            .navigationBarTitleDisplayMode(.inline)
            .gFrameToolbar()
            .onGeometryChange(for: CGFloat.self) { $0.size.width } action: { screenWidth = $0 }
            .toolbar(removing: .title)
            .toolbar {
                ToolbarItem(placement: .topBarLeading) {
                    // The bar gives a leading item its natural width and hides it when it overflows.
                    title
                        .frame(width: naturalWidth > 0 ? min(naturalWidth, room) : nil, alignment: .leading)
                        .background(alignment: .leading) {
                            title.fixedSize().hidden().accessibilityHidden(true)
                                .onGeometryChange(for: CGFloat.self) { $0.size.width } action: { naturalWidth = $0 }
                        }
                }
                .sharedBackgroundVisibility(.hidden)
                if hasActions && actionsOnGlass {
                    GToolbarItemGroup(placement: .topBarTrailing) { actions.modifier(GMeasuredWidth(width: $actionsWidth)) }
                }
                if hasActions && !actionsOnGlass {
                    ToolbarItem(placement: .topBarTrailing) {
                        actions.foregroundStyle(.gInk).modifier(GMeasuredWidth(width: $actionsWidth))
                    }
                    .sharedBackgroundVisibility(.hidden)
                }
            }
    }
}

private struct GMeasuredWidth: ViewModifier {
    @Binding var width: CGFloat

    func body(content: Content) -> some View {
        content.onGeometryChange(for: CGFloat.self) { $0.size.width } action: { new in
            if abs(new - width) > 0.5 { width = new }
        }
    }
}
#endif
