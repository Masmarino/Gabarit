#if os(iOS)
import SwiftUI
import UIKit

public struct GHorizontalPan: UIGestureRecognizerRepresentable {
    let onChanged: (CGFloat) -> Void
    let onEnded: (CGFloat, CGFloat) -> Void

    public init(onChanged: @escaping (CGFloat) -> Void, onEnded: @escaping (CGFloat, CGFloat) -> Void) {
        self.onChanged = onChanged
        self.onEnded = onEnded
    }

    public func makeCoordinator(converter: CoordinateSpaceConverter) -> Coordinator { Coordinator() }

    public func makeUIGestureRecognizer(context: Context) -> UIPanGestureRecognizer {
        let pan = UIPanGestureRecognizer()
        pan.delegate = context.coordinator
        return pan
    }

    public func handleUIGestureRecognizerAction(_ recognizer: UIPanGestureRecognizer, context: Context) {
        let x = recognizer.translation(in: recognizer.view).x
        switch recognizer.state {
        case .changed: onChanged(x)
        case .ended, .cancelled, .failed: onEnded(x, recognizer.velocity(in: recognizer.view).x)
        default: break
        }
    }

    public final class Coordinator: NSObject, UIGestureRecognizerDelegate {
        public func gestureRecognizerShouldBegin(_ recognizer: UIGestureRecognizer) -> Bool {
            guard let pan = recognizer as? UIPanGestureRecognizer else { return false }
            let velocity = pan.velocity(in: pan.view)
            guard abs(velocity.x) > abs(velocity.y) * 1.5 else { return false }
            let start = pan.location(in: nil).x - pan.translation(in: nil).x
            return start > 28
        }

        public func gestureRecognizer(_ recognizer: UIGestureRecognizer,
                               shouldRecognizeSimultaneouslyWith other: UIGestureRecognizer) -> Bool {
            !Self.isNavigationPop(other, near: recognizer)
        }

        public func gestureRecognizer(_ recognizer: UIGestureRecognizer,
                               shouldBeRequiredToFailBy other: UIGestureRecognizer) -> Bool {
            Self.isNavigationPop(other, near: recognizer)
        }

        private static func isNavigationPop(_ other: UIGestureRecognizer, near recognizer: UIGestureRecognizer) -> Bool {
            func pops(_ navigation: UINavigationController) -> Bool {
                other === navigation.interactiveContentPopGestureRecognizer || other === navigation.interactivePopGestureRecognizer
            }
            var responder: UIResponder? = recognizer.view
            while let current = responder {
                if let navigation = current as? UINavigationController { return pops(navigation) }
                responder = current.next
            }
            func search(_ controller: UIViewController?) -> Bool {
                guard let controller else { return false }
                if let navigation = controller as? UINavigationController, pops(navigation) { return true }
                return controller.children.contains { search($0) } || search(controller.presentedViewController)
            }
            return search(recognizer.view?.window?.rootViewController)
        }
    }
}

public struct GVerticalPan: UIGestureRecognizerRepresentable {
    let isEnabled: Bool
    let onEnded: (CGFloat) -> Void

    public init(isEnabled: Bool = true, onEnded: @escaping (CGFloat) -> Void) {
        self.isEnabled = isEnabled
        self.onEnded = onEnded
    }

    public func makeCoordinator(converter: CoordinateSpaceConverter) -> Coordinator { Coordinator() }

    public func makeUIGestureRecognizer(context: Context) -> UIPanGestureRecognizer {
        let pan = UIPanGestureRecognizer()
        pan.delegate = context.coordinator
        return pan
    }

    public func handleUIGestureRecognizerAction(_ recognizer: UIPanGestureRecognizer, context: Context) {
        if recognizer.state == .ended { onEnded(recognizer.translation(in: recognizer.view).y) }
    }

    public func updateUIGestureRecognizer(_ recognizer: UIPanGestureRecognizer, context: Context) {
        recognizer.isEnabled = isEnabled
    }

    public final class Coordinator: NSObject, UIGestureRecognizerDelegate {
        public func gestureRecognizerShouldBegin(_ recognizer: UIGestureRecognizer) -> Bool {
            guard let pan = recognizer as? UIPanGestureRecognizer else { return false }
            let velocity = pan.velocity(in: pan.view)
            return abs(velocity.y) > abs(velocity.x) * 1.5
        }

        public func gestureRecognizer(_ recognizer: UIGestureRecognizer, shouldRecognizeSimultaneouslyWith other: UIGestureRecognizer) -> Bool { true }
    }
}
#endif
