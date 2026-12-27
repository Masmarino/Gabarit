import AppKit
import GabaritApple
import SwiftUI

/// Draws the sections in a window, one after the other, and saves a picture of each.
@MainActor
struct PictureCapture {
    let folder: URL
    let sections: Set<String>
    let appearances: Set<String>?

    func run() {
        let application = NSApplication.shared
        application.setActivationPolicy(.regular)
        Task { await captureAll() }
        application.run()
    }

    private func captureAll() async {
        try? FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        // One window for every picture: Stage Manager sets each new window aside, and its glass is then drawn inactive.
        let window = Self.window()
        bringToFront(window)
        try? await Task.sleep(for: .seconds(2))
        for section in PictureSection.all where sections.isEmpty || sections.contains(section.name) {
            for appearance in PictureAppearance.named(appearances) {
                show(section, appearance, in: window)
                let file = folder.appendingPathComponent("apple-\(section.name)-\(appearance.name).png")
                print(await capture(window, to: file) ? file.path : "FAILED \(file.path)")
            }
        }
        window.close()
        NSApplication.shared.terminate(nil)
    }

    private static func window() -> NSWindow {
        let window = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 400, height: 300),
                              styleMask: [.titled, .fullSizeContentView], backing: .buffered, defer: false)
        window.titlebarAppearsTransparent = true
        window.titleVisibility = .hidden
        for button in [NSWindow.ButtonType.closeButton, .miniaturizeButton, .zoomButton] { window.standardWindowButton(button)?.isHidden = true }
        window.isReleasedWhenClosed = false
        window.animationBehavior = .none
        window.center()
        return window
    }

    private func bringToFront(_ window: NSWindow) {
        window.makeKeyAndOrderFront(nil)
        NSApplication.shared.activate()
    }

    private func show(_ section: PictureSection, _ appearance: PictureAppearance, in window: NSWindow) {
        let host = NSHostingView(rootView: section.page(appearance))
        window.appearance = NSAppearance(named: appearance.isDark ? .darkAqua : .aqua)
        window.contentView = host
        window.setContentSize(host.fittingSize)
        window.center()
        bringToFront(window)
    }

    private func capture(_ window: NSWindow, to file: URL) async -> Bool {
        for attempt in 1...8 {
            if attempt > 1 { bringToFront(window) }
            for _ in 0..<10 where !window.isVisible || !window.occlusionState.contains(.visible) {
                try? await Task.sleep(for: .milliseconds(100))
            }
            window.displayIfNeeded()
            try? await Task.sleep(for: .seconds(1.6))
            try? FileManager.default.removeItem(at: file)
            screencapture(window, to: file)
            // Glass is only drawn in full in the key window of the active app.
            if window.isKeyWindow, NSApplication.shared.isActive, isWhole(file, window) { return true }
            FileHandle.standardError.write(Data("retry \(file.lastPathComponent) (attempt \(attempt))\n".utf8))
        }
        return false
    }

    private func screencapture(_ window: NSWindow, to file: URL) {
        let process = Process()
        process.executableURL = URL(fileURLWithPath: "/usr/sbin/screencapture")
        process.arguments = ["-o", "-x", "-l", "\(window.windowNumber)", file.path]
        try? process.run()
        process.waitUntilExit()
    }

    private func isWhole(_ file: URL, _ window: NSWindow) -> Bool {
        guard let image = NSImageRep(contentsOf: file) else { return false }
        let scale = window.backingScaleFactor
        return abs(CGFloat(image.pixelsWide) - window.frame.width * scale) <= 4 && abs(CGFloat(image.pixelsHigh) - window.frame.height * scale) <= 4
    }
}
