#if canImport(SwiftUI)
import SwiftUI

public struct GReadingPage<Content: View>: View {
    private let width: CGFloat
    private let centered: Bool
    private let content: Content
    @Environment(\.gPageContainer) private var container
    #if os(iOS)
    @Environment(\.horizontalSizeClass) private var sizeClass
    private var large: Bool { sizeClass == .regular }
    #else
    private var large: Bool { true }
    #endif

    public init(width: CGFloat = 900, centered: Bool = false, @ViewBuilder content: () -> Content) {
        self.width = width
        self.centered = centered
        self.content = content()
    }

    public var body: some View {
        ScrollView {
            if large, centered || container != nil {
                GPageContainer(maxWidth: container ?? width) {
                    VStack(alignment: .leading, spacing: 16) { content }
                }
                .padding(.top, 28)
                .padding(.bottom, 48)
            } else {
                VStack(alignment: .leading, spacing: 12) { content }
                    .padding(.horizontal, 16)
                    .padding(.top, 4)
                    .padding(.bottom, 24)
            }
        }
        .scrollIndicators(.hidden)
    }
}
#endif
