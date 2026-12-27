#if canImport(SwiftUI) && os(macOS)
import SwiftUI

/// An app's window: a rail of sections, a bar, the page, and what floats over them.
public struct GAppShell<Rail: View, Bar: View, Page: View, Over: View>: View {
    @ViewBuilder var rail: Rail
    @ViewBuilder var bar: Bar
    @ViewBuilder var page: Page
    @ViewBuilder var over: Over

    private static var railWidth: CGFloat { 92 }
    public static var barHeight: CGFloat { 52 }

    public init(@ViewBuilder rail: () -> Rail, @ViewBuilder bar: () -> Bar,
                @ViewBuilder page: () -> Page, @ViewBuilder over: () -> Over) {
        self.rail = rail()
        self.bar = bar()
        self.page = page()
        self.over = over()
    }

    public var body: some View {
        HStack(spacing: 0) {
            VStack(spacing: 4) { rail }
                .padding(.horizontal, 6)
                .frame(width: Self.railWidth)
            VStack(spacing: 0) {
                HStack(spacing: 12) { bar }
                    .padding(.horizontal, 16)
                    .frame(height: Self.barHeight)
                    .zIndex(1)
                page.frame(maxWidth: .infinity, maxHeight: .infinity)
            }
            .overlay { over }
        }
        .ignoresSafeArea(.container, edges: .top)
        .modifier(GWindowGround())
    }
}

public extension GAppShell where Over == EmptyView {
    init(@ViewBuilder rail: () -> Rail, @ViewBuilder bar: () -> Bar,
         @ViewBuilder page: () -> Page) {
        self.init(rail: rail, bar: bar, page: page) { EmptyView() }
    }
}
#endif
