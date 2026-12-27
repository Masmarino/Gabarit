#if os(iOS)
import SwiftUI
import UIKit

public struct GReplySwipeMark: View {
    let offset: CGFloat
    let threshold: CGFloat

    public init(offset: CGFloat, threshold: CGFloat) {
        self.offset = offset
        self.threshold = threshold
    }

    public var body: some View {
        let progress = min(offset / threshold, 1), ready = offset >= threshold
        Image(systemName: "arrowshape.turn.up.left.fill")
            .font(.system(size: 13, weight: .bold))
            .foregroundStyle(ready ? Color.white : GColor.textSecondary)
            .frame(width: 32, height: 32)
            .background(ready ? GColor.accent : GColor.track, in: Circle())
            .scaleEffect(0.5 + 0.5 * progress)
            .opacity(Double(progress))
            .offset(x: offset / 2 - 16)
            .animation(.spring(response: 0.25, dampingFraction: 0.6), value: ready)
            .accessibilityHidden(true)
    }
}

public struct GReplySwipe: ViewModifier {
    let isEnabled: Bool
    let onDrag: () -> Void
    let onReply: () -> Void
    @State private var offset: CGFloat = 0

    private static let threshold: CGFloat = 56

    public init(isEnabled: Bool, onDrag: @escaping () -> Void = {}, onReply: @escaping () -> Void) {
        self.isEnabled = isEnabled
        self.onDrag = onDrag
        self.onReply = onReply
    }

    public func body(content: Content) -> some View {
        content
            .offset(x: offset)
            .overlay(alignment: .leading) { GReplySwipeMark(offset: offset, threshold: Self.threshold) }
            .gesture(GHorizontalPan(onChanged: { x in
                guard isEnabled, x > 0 else { offset = 0; return }
                onDrag()
                let next = min(x * 0.7, Self.threshold + 20)
                if offset < Self.threshold, next >= Self.threshold { UIImpactFeedbackGenerator(style: .light).impactOccurred() }
                offset = next
            }, onEnded: { _, _ in
                onDrag()
                if offset >= Self.threshold { onReply() }
                withAnimation(.spring(response: 0.3, dampingFraction: 0.8)) { offset = 0 }
            }))
    }
}
#endif
