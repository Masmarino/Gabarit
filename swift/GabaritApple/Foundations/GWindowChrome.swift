#if canImport(SwiftUI) && os(macOS)
import AppKit
import SwiftUI

extension View {
    func gWindowChrome() -> some View { background(GWindowChrome()) }
}

private struct GWindowChrome: NSViewRepresentable {
    func makeNSView(context: Context) -> NSView { WindowWatcher() }
    func updateNSView(_ view: NSView, context: Context) {}

    private final class WindowWatcher: NSView {
        private var updates: NSObjectProtocol?

        override func viewDidMoveToWindow() {
            super.viewDidMoveToWindow()
            if let updates { NotificationCenter.default.removeObserver(updates) }
            updates = nil
            guard let window else { return }
            strip()
            updates = NotificationCenter.default.addObserver(forName: NSWindow.didUpdateNotification, object: window, queue: .main) { [weak self] _ in
                MainActor.assumeIsolated { self?.strip() }
            }
        }

        override func layout() {
            super.layout()
            strip()
        }

        // The system puts the title bar back on its own; setting an equal value would start another update.
        private static let titlebarClass: AnyClass? = NSClassFromString("NSTitlebarContainerView")

        private func strip() {
            guard let window else { return }
            if !window.styleMask.contains(.fullSizeContentView) { window.styleMask.insert(.fullSizeContentView) }
            if !window.titlebarAppearsTransparent { window.titlebarAppearsTransparent = true }
            if window.titleVisibility != .hidden { window.titleVisibility = .hidden }
            if !window.isMovableByWindowBackground { window.isMovableByWindowBackground = true }
            if window.titlebarSeparatorStyle != .none { window.titlebarSeparatorStyle = .none }
            if window.toolbar != nil { window.toolbar = nil }
            guard let titlebarClass = Self.titlebarClass else { return }
            for view in window.contentView?.superview?.subviews ?? [] where view.isKind(of: titlebarClass) && !view.isHidden {
                view.isHidden = true
            }
        }
    }
}

/// Weak: the window owns the view that holds it.
final class GWindowHolder {
    weak var window: NSWindow?
}

struct GWindowReader: NSViewRepresentable {
    let found: (NSWindow) -> Void

    func makeNSView(context: Context) -> NSView { Reader(found: found) }
    func updateNSView(_ view: NSView, context: Context) {}

    private final class Reader: NSView {
        let found: (NSWindow) -> Void
        init(found: @escaping (NSWindow) -> Void) {
            self.found = found
            super.init(frame: .zero)
        }

        @available(*, unavailable) required init?(coder: NSCoder) { nil }

        override func viewDidMoveToWindow() {
            super.viewDidMoveToWindow()
            if let window { found(window) }
        }
    }
}
#endif
