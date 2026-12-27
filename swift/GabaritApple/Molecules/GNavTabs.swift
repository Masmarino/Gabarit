#if canImport(SwiftUI)
import SwiftUI

public struct GNavTabs<Tab: Hashable>: View {
    let tabs: [Tab]
    let title: (Tab) -> String
    @Binding var selection: Tab

    public init(tabs: [Tab], title: @escaping (Tab) -> String, selection: Binding<Tab>) {
        self.tabs = tabs
        self.title = title
        _selection = selection
    }

    public var body: some View {
        GLensSegments(items: tabs, title: title, selection: $selection)
            .accessibilityAddTraits(.isTabBar)
    }
}
#endif
