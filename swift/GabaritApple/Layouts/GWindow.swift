#if canImport(SwiftUI) && os(macOS)
import SwiftUI

public struct GWindow<Icon: View, Content: View>: View {
    let title: String
    var subtitle: String?
    var close: (() -> Void)?
    @ViewBuilder var icon: Icon
    @ViewBuilder var content: Content
    @State private var holder = GWindowHolder()

    public init(title: String, subtitle: String? = nil, close: (() -> Void)? = nil, @ViewBuilder icon: () -> Icon,
                @ViewBuilder content: () -> Content) {
        self.title = title
        self.subtitle = subtitle
        self.close = close
        self.icon = icon()
        self.content = content()
    }

    public var body: some View {
        VStack(spacing: 0) {
            GWindowHeader(title: title, subtitle: subtitle) {
                icon
            } trailing: {
                GCloseButton { (close ?? { holder.window?.performClose(nil) })() }
            }
            VStack(spacing: 0) { content }.frame(maxWidth: .infinity, maxHeight: .infinity)
        }
        .ignoresSafeArea(.container, edges: .top)
        .modifier(GWindowGround())
        .gWindowChrome()
        .background(GWindowReader { holder.window = $0 })
    }
}

public extension GWindow where Icon == EmptyView {
    init(title: String, subtitle: String? = nil, close: (() -> Void)? = nil, @ViewBuilder content: () -> Content) {
        self.init(title: title, subtitle: subtitle, close: close, icon: { EmptyView() }, content: content)
    }
}

struct GWindowGround: ViewModifier {
    @Environment(\.gGroundPainted) private var painted
    @Environment(\.gGround) private var ground

    func body(content: Content) -> some View {
        if !painted { content.gGround(ground) } else { content }
    }
}
#endif
