#if canImport(SwiftUI)
import SwiftUI

public struct GSectionHeader<Actions: View>: View {
    let title: String
    let detail: String?
    let actions: Actions

    public init(_ title: String, detail: String? = nil, @ViewBuilder actions: () -> Actions = { EmptyView() }) {
        self.title = title
        self.detail = detail
        self.actions = actions()
    }

    public var body: some View {
        HStack(spacing: 10) {
            Text(title).font(GFont.headline).foregroundStyle(.gInk).accessibilityAddTraits(.isHeader)
            if let detail { Text(detail).font(GFont.callout).foregroundStyle(.gInk2) }
            Spacer(minLength: 0)
            actions
        }
        .frame(minHeight: 34)
    }
}

public struct GGroupTitle: View {
    let title: String

    public init(_ title: String) { self.title = title }

    public var body: some View {
        Text(title).font(GFont.headline).foregroundStyle(.gInk).accessibilityAddTraits(.isHeader)
            .frame(maxWidth: .infinity, alignment: .leading).padding(.top, 6)
    }
}

public struct GSidebarCaption: View {
    let title: String

    public init(_ title: String) { self.title = title }

    public var body: some View {
        Text(title)
            .font(GFont.caption.weight(.semibold))
            .foregroundStyle(.gInk2)
            .padding(.horizontal, 10).padding(.bottom, 4)
            .frame(maxWidth: .infinity, alignment: .leading)
            .accessibilityAddTraits(.isHeader)
    }
}

public struct GDisclosureTexts: Sendable {
    let label: String, collapsed: String, expanded: String, add: String, addHelp: String

    public init(label: String, collapsed: String, expanded: String, add: String = "", addHelp: String = "") {
        self.label = label
        self.collapsed = collapsed
        self.expanded = expanded
        self.add = add
        self.addHelp = addHelp
    }
}

public struct GDisclosureHeader: View {
    public static let height: CGFloat = 30

    let title: String
    let collapsed: Bool
    let count: Int
    let arrow: CGFloat
    let drop: GDropPlace?
    let texts: GDisclosureTexts
    let onToggle: () -> Void
    let onAdd: (() -> Void)?

    public init(_ title: String, collapsed: Bool, count: Int, arrow: CGFloat = 8, drop: GDropPlace? = nil, texts: GDisclosureTexts,
                onToggle: @escaping () -> Void, onAdd: (() -> Void)? = nil) {
        self.title = title
        self.collapsed = collapsed
        self.count = count
        self.arrow = arrow
        self.drop = drop
        self.texts = texts
        self.onToggle = onToggle
        self.onAdd = onAdd
    }

    public var body: some View {
        HStack(spacing: 4) {
            Button(action: onToggle) {
                HStack(spacing: 5) {
                    Image(systemName: "chevron.down").font(.system(size: arrow, weight: .bold))
                        .rotationEffect(.degrees(collapsed ? -90 : 0))
                        .frame(width: 10)
                    Text(title).font(GFont.caption.weight(.semibold)).lineLimit(1)
                    if collapsed { Text("\(count)").font(GFont.caption2.monospacedDigit()) }
                    Spacer(minLength: 0)
                }
                .foregroundStyle(.gInk2)
                .contentShape(Rectangle())
            }
            .buttonStyle(.plain)
            .accessibilityLabel(texts.label)
            .accessibilityValue(collapsed ? texts.collapsed : texts.expanded)
            if let onAdd {
                Button(action: onAdd) {
                    Image(systemName: "plus").font(.system(size: 11, weight: .semibold))
                        .foregroundStyle(.gInk2)
                        .frame(width: Self.height - 4, height: Self.height - 4)
                        .contentShape(Rectangle())
                }
                .buttonStyle(.plain)
                .help(texts.addHelp)
                .accessibilityLabel(texts.add)
            }
        }
        .padding(.leading, 6).padding(.trailing, 8)
        .frame(height: Self.height)
        .overlay(alignment: drop == .after ? .bottom : .top) {
            if let drop { GInsertionMark().offset(y: drop == .after ? 2 : -2) }
        }
        .gPointer()
    }
}
#endif
