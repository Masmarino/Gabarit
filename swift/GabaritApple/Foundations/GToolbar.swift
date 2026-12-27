#if canImport(SwiftUI)
import SwiftUI

public extension EnvironmentValues {
    @Entry var gInSheet = false
}

public extension View {
    /// Gabarit's top bar on iPhone and iPad: transparent, the ground runs under it.
    func gFrameToolbar() -> some View { modifier(GFrameToolbar()) }
}

private struct GFrameToolbar: ViewModifier {
    @Environment(\.gResolvedGround) private var ground

    func body(content: Content) -> some View {
        #if os(iOS)
        content
            .toolbarBackground(.hidden, for: .navigationBar)
            .toolbarColorScheme(ground.colorScheme, for: .navigationBar)
            .scrollEdgeEffectStyle(.soft, for: .top)
        #else
        content
        #endif
    }
}

public struct GToolbarItem<Content: View>: ToolbarContent {
    let placement: ToolbarItemPlacement
    @ViewBuilder let content: () -> Content

    public init(placement: ToolbarItemPlacement, @ViewBuilder content: @escaping () -> Content) {
        self.placement = placement
        self.content = content
    }

    public var body: some ToolbarContent {
        ToolbarItem(placement: placement) { content().gBarItem() }
    }
}

public struct GToolbarItemGroup<Content: View>: ToolbarContent {
    let placement: ToolbarItemPlacement
    @ViewBuilder let content: () -> Content

    public init(placement: ToolbarItemPlacement, @ViewBuilder content: @escaping () -> Content) {
        self.placement = placement
        self.content = content
    }

    public var body: some ToolbarContent {
        ToolbarItemGroup(placement: placement) { content().gBarItem() }
    }
}

private extension View {
    func gBarItem() -> some View {
        #if os(iOS)
        foregroundStyle(.gInk)
        #else
        self
        #endif
    }
}
#endif
