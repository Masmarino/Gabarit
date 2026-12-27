import AppKit
import GabaritApple
import SwiftUI

@MainActor
final class GalleryApp: NSObject, NSApplicationDelegate {
    private let settings: GallerySettings
    private var window: NSWindow?

    init(settings: GallerySettings) { self.settings = settings }

    func run() {
        let application = NSApplication.shared
        application.setActivationPolicy(.regular)
        application.delegate = self
        application.mainMenu = Self.menu()
        withExtendedLifetime(self) { application.run() }
    }

    func applicationDidFinishLaunching(_ notification: Notification) {
        let window = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 1180, height: 780),
                              styleMask: [.titled, .closable, .miniaturizable, .resizable], backing: .buffered, defer: false)
        window.title = "Gabarit"
        window.contentMinSize = NSSize(width: 860, height: 520)
        window.isReleasedWhenClosed = false
        let host = NSHostingView(rootView: GalleryView(settings: settings))
        host.sizingOptions = []
        window.contentView = host
        window.center()
        self.window = window
        Task { await bringToFront(window) }
    }

    /// The system may refuse the first request of an app started from a terminal, and Stage Manager then sets its window aside.
    private func bringToFront(_ window: NSWindow) async {
        for _ in 0..<10 {
            window.makeKeyAndOrderFront(nil)
            NSApplication.shared.activate()
            try? await Task.sleep(for: .milliseconds(300))
            if NSApplication.shared.isActive, window.isKeyWindow { return }
        }
    }

    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool { true }

    private static func menu() -> NSMenu {
        let bar = NSMenu()
        func add(_ title: String, _ items: [NSMenuItem]) {
            let menu = NSMenu(title: title)
            items.forEach(menu.addItem)
            let item = NSMenuItem()
            item.submenu = menu
            bar.addItem(item)
        }
        func item(_ title: String, _ action: Selector, _ key: String) -> NSMenuItem { NSMenuItem(title: title, action: action, keyEquivalent: key) }
        add("Gabarit", [
            item("Hide Gabarit", #selector(NSApplication.hide(_:)), "h"),
            .separator(),
            item("Quit Gabarit", #selector(NSApplication.terminate(_:)), "q"),
        ])
        add("Edit", [
            item("Undo", Selector(("undo:")), "z"),
            item("Redo", Selector(("redo:")), "Z"),
            .separator(),
            item("Cut", #selector(NSText.cut(_:)), "x"),
            item("Copy", #selector(NSText.copy(_:)), "c"),
            item("Paste", #selector(NSText.paste(_:)), "v"),
            item("Select All", #selector(NSText.selectAll(_:)), "a"),
        ])
        add("Window", [
            item("Close", #selector(NSWindow.performClose(_:)), "w"),
            item("Minimize", #selector(NSWindow.performMiniaturize(_:)), "m"),
            item("Zoom", #selector(NSWindow.performZoom(_:)), ""),
        ])
        return bar
    }
}
