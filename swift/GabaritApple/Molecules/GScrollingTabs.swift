#if canImport(SwiftUI)
import SwiftUI

public struct GScrollingTabs<Tab: Hashable>: View {
    @Binding var selection: Tab
    let tabs: [Tab]
    let title: (Tab) -> String
    let isLocked: (Tab) -> Bool

    public init(selection: Binding<Tab>, tabs: [Tab], title: @escaping (Tab) -> String, isLocked: @escaping (Tab) -> Bool = { _ in false }) {
        _selection = selection
        self.tabs = tabs
        self.title = title
        self.isLocked = isLocked
    }

    public var body: some View {
        ScrollViewReader { reader in
            ScrollView(.horizontal) {
                HStack(spacing: 20) {
                    ForEach(tabs, id: \.self) { tab in
                        let selected = tab == selection
                        Button { selection = tab } label: {
                            HStack(spacing: 4) {
                                if isLocked(tab) {
                                    Image(systemName: "lock.fill").font(.system(size: 10, weight: .semibold)).foregroundStyle(GColor.textSecondary)
                                }
                                Text(title(tab))
                            }
                            .font(selected ? GFont.callout.weight(.semibold) : GFont.callout)
                            .foregroundStyle(selected ? GColor.textPrimary : GColor.textSecondary)
                            .frame(height: 44)
                            .overlay(alignment: .bottom) { if selected { GDivider(color: GColor.accent, thickness: 2.5) } }
                            .contentShape(Rectangle())
                        }
                        .buttonStyle(.plain)
                        .id(tab)
                        .accessibilityAddTraits(selected ? .isSelected : [])
                    }
                }
                .padding(.horizontal, 16)
            }
            .scrollIndicators(.hidden)
            .overlay(alignment: .bottom) { GDivider() }
            .onChange(of: selection) { _, tab in withAnimation(.snappy(duration: 0.2)) { reader.scrollTo(tab, anchor: .center) } }
        }
    }
}
#endif
