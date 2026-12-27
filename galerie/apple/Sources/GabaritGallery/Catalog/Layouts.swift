import AppKit
import GabaritApple
import SwiftUI

extension GalleryEntry {
    static var layouts: [GalleryEntry] { [
        GalleryEntry("GAppShell", .layouts) {
            Live("Messages") { page in
                GAppShell {
                    ForEach([("Today", "sun.max"), ("Messages", "bubble.left"), ("Spaces", "square.grid.2x2")], id: \.0) { name, symbol in
                        GRailItem(title: name, systemImage: symbol, current: page.wrappedValue == name) { page.wrappedValue = name }
                    }
                    Spacer()
                } bar: {
                    GBarTitle(title: page.wrappedValue, subtitle: "2 unread")
                    Spacer()
                } page: {
                    GEmptyState(systemImage: "tray", title: page.wrappedValue, message: "The page of the chosen section.")
                }
                .frame(height: 420)
                .gOutline()
            }
        },
        GalleryEntry("GWindow", .layouts) {
            Button("Open a window") { WindowSample.open() }.buttonStyle(GButtonStyle(variant: .primary))
        },
        GalleryEntry("GFlowLayout", .layouts) {
            GFlowLayout { ForEach(Samples.people + ["A longer name", "Another one"], id: \.self) { GDotChip($0, color: Samples.hue($0)) } }
                .frame(maxWidth: 260)
        },
        GalleryEntry("GPageContainer", .layouts) {
            GPageContainer(maxWidth: 420) { Text(Samples.long).foregroundStyle(.gInk).padding(16).gContentCard() }
        },
        GalleryEntry("GTwoColumns", .layouts) {
            GTwoColumns(minimum: 220) {
                Text("Leading").foregroundStyle(.gInk).padding(16).gContentCard()
            } trailing: {
                Text("Trailing, below when the page is narrow").foregroundStyle(.gInk).padding(16).gContentCard()
            }
        },
        .phoneOnly("GStackedTitle", .layouts, others: ["gFloatingHeader"]),
    ] }
}

@MainActor
private enum WindowSample {
    static func open() {
        let window = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 460, height: 320), styleMask: [.titled, .closable, .resizable],
                              backing: .buffered, defer: false)
        window.isReleasedWhenClosed = false
        window.contentView = NSHostingView(rootView: GWindow(title: "Settings", subtitle: "Gabarit") {
            GEmptyState(systemImage: "macwindow", title: "A window", message: "Its header replaces the system's title bar.")
        })
        window.center()
        window.makeKeyAndOrderFront(nil)
    }
}
