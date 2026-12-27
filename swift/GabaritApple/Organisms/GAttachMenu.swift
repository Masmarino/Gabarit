#if canImport(SwiftUI)
import SwiftUI

public struct GAttachEntry: Identifiable {
    public let id: String
    public let title: String
    public let symbol: String
    public let run: () -> Void

    public init(id: String, title: String, symbol: String, run: @escaping () -> Void) {
        self.id = id
        self.title = title
        self.symbol = symbol
        self.run = run
    }
}

public struct GAttachMenu: View {
    let entries: [GAttachEntry]
    let buttonSize: CGFloat
    let closeTitle: String
    let onClose: () -> Void
    @State private var shown = false

    public init(_ entries: [GAttachEntry], buttonSize: CGFloat = 44, closeTitle: String, onClose: @escaping () -> Void) {
        self.entries = entries
        self.buttonSize = buttonSize
        self.closeTitle = closeTitle
        self.onClose = onClose
    }

    private static var spring: Animation { .spring(response: 0.42, dampingFraction: 0.78) }

    public var body: some View {
        ZStack(alignment: .bottomLeading) {
            Rectangle().fill(.ultraThinMaterial)
                .overlay(Color.black.opacity(0.12))
                .ignoresSafeArea()
                .opacity(shown ? 1 : 0)
                .onTapGesture { close() }
            VStack(alignment: .leading, spacing: 16) {
                ForEach(Array(entries.enumerated()), id: \.element.id) { index, entry in
                    let rank = entries.count - index
                    Button { close(then: entry.run) } label: {
                        HStack(spacing: 14) {
                            GSymbolDisc(entry.symbol, size: 48, font: .system(size: 20, weight: .semibold), ground: GPalette.graphite950)
                            Text(entry.title).font(GFont.title3).foregroundStyle(GColor.textPrimary)
                        }
                        .contentShape(Rectangle())
                    }
                    .buttonStyle(.plain)
                    .scaleEffect(shown ? 1 : 0.3, anchor: .bottomLeading)
                    .offset(y: shown ? 0 : CGFloat(rank) * 64)
                    .opacity(shown ? 1 : 0)
                    .animation(Self.spring.delay(shown ? Double(rank - 1) * 0.03 : 0), value: shown)
                }
                Button { close() } label: {
                    Image(systemName: "plus").font(.system(size: 18, weight: .semibold)).foregroundStyle(GColor.textPrimary.opacity(0.75))
                        .rotationEffect(.degrees(shown ? 45 : 0))
                        .frame(width: buttonSize, height: buttonSize)
                        .gSurface(Circle())
                }
                .buttonStyle(.plain)
                .accessibilityLabel(closeTitle)
            }
            .padding(.leading, 12).padding(.bottom, 8)
        }
        .gesture(DragGesture(minimumDistance: 20).onEnded { if $0.translation.height > 50 { close() } })
        .onAppear { withAnimation(Self.spring) { shown = true } }
        .sensoryFeedback(.impact(weight: .light), trigger: shown) { _, now in now }
        .accessibilityAddTraits(.isModal)
    }

    private func close(then action: (() -> Void)? = nil) {
        withAnimation(.easeIn(duration: 0.18)) { shown = false }
        Task { @MainActor in
            try? await Task.sleep(for: .milliseconds(200))
            onClose()
            action?()
        }
    }
}
#endif
