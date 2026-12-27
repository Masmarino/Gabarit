#if os(iOS)
import SwiftUI
import UIKit

public struct GSwipeRow<ID: Hashable, Content: View, Leading: View, Trailing: View>: View {
    let id: ID
    @Binding var opened: ID?
    let leadingWidth: CGFloat
    let trailingWidth: CGFloat
    let onFullSwipe: (() -> Void)?
    let content: Content
    let leading: Leading
    let trailing: Trailing

    @State private var rest: CGFloat = 0
    @State private var drag: CGFloat = 0
    @State private var pastFull = false

    public init(id: ID, opened: Binding<ID?>, leadingWidth: CGFloat = 0, trailingWidth: CGFloat = 0, onFullSwipe: (() -> Void)? = nil,
                @ViewBuilder content: () -> Content, @ViewBuilder leading: () -> Leading, @ViewBuilder trailing: () -> Trailing) {
        self.id = id
        _opened = opened
        self.leadingWidth = leadingWidth
        self.trailingWidth = trailingWidth
        self.onFullSwipe = onFullSwipe
        self.content = content()
        self.leading = leading()
        self.trailing = trailing()
    }

    private var fullSwipe: CGFloat { trailingWidth + 110 }

    private var offset: CGFloat {
        let raw = rest + drag
        let low = onFullSwipe == nil ? -trailingWidth : -(fullSwipe + 40)
        if raw > leadingWidth { return leadingWidth + (raw - leadingWidth) * 0.25 }
        if raw < low { return low + (raw - low) * 0.25 }
        return raw
    }

    public var body: some View {
        ZStack {
            HStack(spacing: 0) {
                leading.frame(width: max(0, offset)).clipped()
                Spacer(minLength: 0)
                trailing.frame(width: max(0, -offset)).clipped()
            }
            content
                .offset(x: offset)
                .overlay {
                    // Open, the row closes on a tap instead of running its own action.
                    if rest != 0 { Color.clear.contentShape(Rectangle()).onTapGesture { close() }.offset(x: offset) }
                }
        }
        .gesture(GHorizontalPan(onChanged: { x in
            if opened != id { opened = id }
            drag = x
            let past = onFullSwipe != nil && rest + x < -fullSwipe
            if past != pastFull {
                pastFull = past
                UIImpactFeedbackGenerator(style: .medium).impactOccurred()
            }
        }, onEnded: { x, velocity in
            let final = rest + x
            pastFull = false
            withAnimation(.spring(duration: 0.3, bounce: 0.15)) {
                drag = 0
                if let onFullSwipe, final < -fullSwipe {
                    rest = 0
                    onFullSwipe()
                } else if leadingWidth > 0, final > leadingWidth / 2 || (velocity > 500 && final > 0) {
                    rest = leadingWidth
                } else if trailingWidth > 0, final < -trailingWidth / 2 || (velocity < -500 && final < 0) {
                    rest = -trailingWidth
                } else {
                    rest = 0
                }
            }
            if rest == 0, opened == id { opened = nil }
        }))
        .onChange(of: opened) { _, now in
            if now != id, rest != 0 { withAnimation(.spring(duration: 0.3, bounce: 0.1)) { rest = 0 } }
        }
    }

    private func close() {
        withAnimation(.spring(duration: 0.3, bounce: 0.1)) { rest = 0 }
        if opened == id { opened = nil }
    }
}

public struct GSwipeActionFace: View {
    let title: String
    let symbol: String
    let color: Color

    public init(_ title: String, symbol: String, color: Color) {
        self.title = title
        self.symbol = symbol
        self.color = color
    }

    public var body: some View {
        VStack(spacing: 4) {
            Image(systemName: symbol).font(.system(size: 19, weight: .semibold))
            Text(title).font(GFont.caption2.weight(.semibold)).lineLimit(1).minimumScaleFactor(0.7)
        }
        .foregroundStyle(.white)
        .frame(width: GSwipeAction.width)
        .frame(maxHeight: .infinity)
        .background(color)
    }
}

public struct GSwipeAction: View {
    public static let width: CGFloat = 84

    let title: String
    let symbol: String
    let color: Color
    let action: () -> Void

    public init(_ title: String, symbol: String, color: Color, action: @escaping () -> Void) {
        self.title = title
        self.symbol = symbol
        self.color = color
        self.action = action
    }

    public var body: some View {
        Button(action: action) { GSwipeActionFace(title, symbol: symbol, color: color) }.buttonStyle(.plain).accessibilityLabel(title)
    }
}
#endif
