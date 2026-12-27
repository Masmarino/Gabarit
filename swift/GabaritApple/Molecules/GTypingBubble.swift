#if canImport(SwiftUI)
import SwiftUI

public struct GTypingBubble<Avatar: View>: View {
    let title: String?
    let avatar: Avatar
    @State private var phase = 0.0

    public init(_ title: String? = nil, @ViewBuilder avatar: () -> Avatar) {
        self.title = title
        self.avatar = avatar()
    }

    public var body: some View {
        HStack(alignment: .bottom, spacing: 6) {
            avatar
            HStack(spacing: 4) {
                ForEach(0..<3) { index in
                    Circle().fill(Color.secondary)
                        .frame(width: 7, height: 7)
                        .opacity(0.35 + 0.65 * max(0, sin(phase - Double(index) * 0.9)))
                        .offset(y: -2 * max(0, sin(phase - Double(index) * 0.9)))
                }
            }
            .padding(.horizontal, 12).padding(.vertical, 10)
            .background { GTailedBubble().fill(GColor.surface).gShadow(GShadowValues.card) }
            .overlay { GTailedBubble().stroke(GColor.hairline, lineWidth: 1) }
            .gBubbleRim(Capsule())
            if let title { Text(title).font(GFont.caption.weight(.medium)).foregroundStyle(.gInk2) }
        }
        .onAppear {
            withAnimation(.linear(duration: 1.2).repeatForever(autoreverses: false)) { phase = .pi * 2 }
        }
        .transition(.scale(scale: 0.6, anchor: .bottomLeading).combined(with: .opacity))
    }
}

struct GTailedBubble: Shape {
    init() {}

    func path(in rect: CGRect) -> Path {
        var path = Path(roundedRect: rect, cornerRadius: min(rect.height / 2, 18), style: .continuous)
        path.addEllipse(in: CGRect(x: rect.minX - 3, y: rect.maxY - 8, width: 9, height: 9))
        path.addEllipse(in: CGRect(x: rect.minX - 8, y: rect.maxY - 3, width: 4, height: 4))
        return path
    }
}
#endif
