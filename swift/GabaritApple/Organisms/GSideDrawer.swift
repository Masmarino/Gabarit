#if canImport(SwiftUI)
import SwiftUI

public extension View {
    func gSideDrawer<Drawer: View>(isPresented: Binding<Bool>, @ViewBuilder drawer: () -> Drawer) -> some View {
        modifier(GSideDrawer(isPresented: isPresented, drawer: drawer()))
    }
}

private struct GSideDrawer<Drawer: View>: ViewModifier {
    @Binding var isPresented: Bool
    let drawer: Drawer
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @State private var dragged: CGFloat?
    @State private var horizontal: Bool?
    private let widthFraction: CGFloat = 0.85
    private let maxWidth: CGFloat = 340
    private let edge: CGFloat = 18

    func body(content: Content) -> some View {
        content.overlay {
            GeometryReader { proxy in
                let width = min(proxy.size.width * widthFraction, maxWidth)
                let offset = dragged ?? (isPresented ? 0 : -width)
                let progress = width > 0 ? max(0, min(1, (offset + width) / width)) : (isPresented ? 1 : 0)
                ZStack(alignment: .leading) {
                    Color.black.opacity(0.35 * progress)
                        .ignoresSafeArea()
                        .onTapGesture { set(false) }
                        .allowsHitTesting(isPresented)
                        .accessibilityAddTraits(.isButton)
                        .accessibilityLabel(gText("Close"))
                        .accessibilityHidden(!isPresented)
                    drawer
                        .frame(width: width)
                        .frame(maxHeight: .infinity)
                        .gGlass(.thick, in: UnevenRoundedRectangle(bottomTrailingRadius: GRadius.glass, topTrailingRadius: GRadius.glass, style: .continuous))
                        .offset(x: offset)
                        .simultaneousGesture(DragGesture(minimumDistance: 10)
                            .onChanged { follow($0, opening: false, width: width) }
                            .onEnded { release($0, opening: false, width: width) })
                        .allowsHitTesting(isPresented)
                        .accessibilityHidden(!isPresented)
                        .accessibilityAddTraits(isPresented ? .isModal : [])
                        .accessibilityAction(.escape) { set(false) }
                    if !isPresented {
                        Color.clear
                            .frame(width: edge)
                            .frame(maxHeight: .infinity)
                            .contentShape(Rectangle())
                            .gesture(DragGesture(minimumDistance: 10)
                                .onChanged { follow($0, opening: true, width: width) }
                                .onEnded { release($0, opening: true, width: width) })
                    }
                }
            }
            .ignoresSafeArea()
        }
    }

    private func follow(_ drag: DragGesture.Value, opening: Bool, width: CGFloat) {
        let move = drag.translation
        // A drag the system cancels never ends: a new one starts from its direction again.
        if dragged == nil, hypot(move.width, move.height) < 14 { horizontal = nil }
        if horizontal == nil { horizontal = (opening ? move.width : abs(move.width)) > abs(move.height) }
        guard horizontal == true else { return }
        dragged = opening ? min(width, move.width) - width : min(0, max(-width, move.width))
    }

    private func release(_ drag: DragGesture.Value, opening: Bool, width: CGFloat) {
        defer { horizontal = nil }
        guard dragged != nil else { return }
        let direction: CGFloat = opening ? 1 : -1
        let passes = drag.translation.width * direction > width * 0.3 || drag.predictedEndTranslation.width * direction > width * 0.5
        passes ? set(opening) : cancel()
    }

    private func set(_ presented: Bool) {
        withAnimation(reduceMotion ? nil : GAnimation.smooth) {
            isPresented = presented
            dragged = nil
        }
    }

    private func cancel() {
        withAnimation(reduceMotion ? nil : GAnimation.bouncy) { dragged = nil }
    }
}
#endif
