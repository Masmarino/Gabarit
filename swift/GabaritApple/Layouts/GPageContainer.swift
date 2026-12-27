#if canImport(SwiftUI)
import SwiftUI

public extension EnvironmentValues {
    @Entry var gPageContainer: CGFloat?
}

public struct GPageContainer<Content: View>: View {
    var maxWidth: CGFloat
    @ViewBuilder let content: Content

    public init(maxWidth: CGFloat = GFormMetrics.wide, @ViewBuilder content: () -> Content) {
        self.maxWidth = maxWidth
        self.content = content()
    }

    public var body: some View {
        content
            .frame(maxWidth: maxWidth, alignment: .leading)
            .padding(.horizontal, GFormMetrics.pageMargin)
            .frame(maxWidth: .infinity, alignment: .center)
    }
}
#endif
