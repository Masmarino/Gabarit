#if canImport(SwiftUI)
import SwiftUI

/// The change of page.
public extension AnyTransition {
    static func gPage(reduceMotion: Bool = false) -> AnyTransition {
        let fade = AnyTransition.opacity
        let rise = reduceMotion ? fade : fade.combined(with: .offset(y: GAnimationValues.pageRise))
        return .asymmetric(insertion: rise, removal: fade).animation(GAnimation.page)
    }

    static var gPage: AnyTransition { gPage() }

    static var gGround: AnyTransition { AnyTransition.opacity.animation(GAnimation.ground) }
}

public extension View {
    func gPageAppear<V: Equatable>(value: V) -> some View {
        modifier(GPageAppear(value: value))
    }

    func gPageAppear() -> some View {
        modifier(GPageAppear(value: 0))
    }
}

private struct GPageAppear<V: Equatable>: ViewModifier {
    let value: V
    @State private var shown = false
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    func body(content: Content) -> some View {
        content
            .opacity(shown ? 1 : 0)
            .offset(y: shown || reduceMotion ? 0 : GAnimationValues.pageRise)
            .onAppear { reveal() }
            .onChange(of: value) {
                var hide = Transaction()
                hide.disablesAnimations = true
                withTransaction(hide) { shown = false }
                // Hidden and revealed in the same turn, SwiftUI would animate nothing.
                Task { @MainActor in reveal() }
            }
    }

    private func reveal() {
        withAnimation(reduceMotion ? GAnimation.quick : GAnimation.page) { shown = true }
    }
}
#endif
