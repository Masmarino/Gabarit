#if canImport(SwiftUI)
import SwiftUI

public struct GCommandItem: Identifiable {
    public let id: String
    public let label: String
    public var detail: String?
    public let icon: String
    public var keywords: [String]
    public var shortcut: String?
    public let perform: () -> Void

    public init(id: String, label: String, detail: String? = nil, icon: String, keywords: [String] = [],
                shortcut: String? = nil, perform: @escaping () -> Void) {
        self.id = id
        self.label = label
        self.detail = detail
        self.icon = icon
        self.keywords = keywords
        self.shortcut = shortcut
        self.perform = perform
    }
}

public struct GCommandGroup: Identifiable {
    public let title: String
    public let items: [GCommandItem]
    public var id: String { title }

    public init(title: String, items: [GCommandItem]) {
        self.title = title
        self.items = items
    }
}

public extension Notification.Name {
    static let gOpenCommandPalette = Notification.Name("gabarit.open-command-palette")
}

public struct GCommandPaletteToggle: Equatable {
    let toggle: () -> Void
    public func callAsFunction() { toggle() }
    public static func == (_: Self, _: Self) -> Bool { true }
}

public extension EnvironmentValues {
    @Entry var gToggleCommandPalette: GCommandPaletteToggle?
}

public extension View {
    func gCommandPalette(isPresented: Binding<Bool>, prompt: String? = nil, groups: @escaping () -> [GCommandGroup]) -> some View {
        ZStack {
            accessibilityHidden(isPresented.wrappedValue)
                .environment(\.gToggleCommandPalette, GCommandPaletteToggle { isPresented.wrappedValue.toggle() })
            if isPresented.wrappedValue {
                GCommandPaletteView(isPresented: isPresented, prompt: prompt, groups: groups())
                    .transition(.opacity)
                    .zIndex(200)
            }
        }
        .animation(.easeOut(duration: 0.15), value: isPresented.wrappedValue)
        .background {
            // Invisible: it only carries the shortcut.
            Button(gText("Quick search")) { isPresented.wrappedValue.toggle() }
                .keyboardShortcut("k", modifiers: .command)
                .opacity(0)
                .accessibilityHidden(true)
        }
        .onReceive(NotificationCenter.default.publisher(for: .gOpenCommandPalette)) { _ in isPresented.wrappedValue = true }
    }
}

public struct GCommandKButton: View {
    @Environment(\.gToggleCommandPalette) private var toggle

    public init() {}

    public var body: some View {
        Button { toggle?() ?? NotificationCenter.default.post(name: .gOpenCommandPalette, object: nil) } label: {
            GLive { hovering, pressed in
                VStack(spacing: 3) {
                    Image(systemName: "magnifyingglass").font(.system(size: 15))
                    Text("⌘ + K").font(GFont.caption.weight(.medium)).lineLimit(1).minimumScaleFactor(0.7)
                }
                .foregroundStyle(hovering ? .gInk : .gInk2)
                .frame(maxWidth: .infinity, minHeight: 48)
                .background(pressed ? GColor.press : hovering ? GColor.rowHover : .clear, in: .rect(cornerRadius: GRadius.sm))
                .contentShape(Rectangle())
            }
        }
        .buttonStyle(GLiveStyle())
        .help(gText("Quick search (⌘ + K)"))
        .accessibilityLabel(gText("Quick search"))
        .accessibilityHint(gText("Shortcut: Command K"))
    }
}
#endif
