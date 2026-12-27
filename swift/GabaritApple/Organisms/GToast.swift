#if canImport(SwiftUI)
import SwiftUI

public struct GToast: Identifiable, Equatable, Sendable {
    public let id = UUID()
    public let text: String
    public let systemImage: String

    public init(_ text: String, systemImage: String) {
        self.text = text
        self.systemImage = systemImage
    }
}

@MainActor @Observable
public final class GToastCenter {
    public private(set) var current: GToast?
    private var dismissal: Task<Void, Never>?

    public init() {}

    public func show(_ text: String, systemImage: String, for duration: Duration = .seconds(2.5)) {
        dismissal?.cancel()
        current = GToast(text, systemImage: systemImage)
        AccessibilityNotification.Announcement(text).post()
        dismissal = Task { [weak self] in
            try? await Task.sleep(for: duration)
            guard !Task.isCancelled else { return }
            self?.current = nil
        }
    }

    public func dismiss() {
        dismissal?.cancel()
        current = nil
    }
}

public extension View {
    func gToastOverlay(_ center: GToastCenter) -> some View {
        modifier(GToastOverlay(center: center))
    }
}

private struct GToastOverlay: ViewModifier {
    let center: GToastCenter
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    func body(content: Content) -> some View {
        content
            .overlay(alignment: .bottom) {
                if let toast = center.current {
                    GToastLabel(text: toast.text, systemImage: toast.systemImage)
                        .transition(.move(edge: .bottom).combined(with: .opacity))
                        .padding(.bottom, GSpacing.xxl)
                }
            }
            .animation(reduceMotion ? nil : GAnimation.bouncy, value: center.current)
    }
}

public struct GToastLabel: View {
    let text: String
    let systemImage: String

    public init(text: String, systemImage: String) {
        self.text = text
        self.systemImage = systemImage
    }

    public var body: some View {
        Label(text, systemImage: systemImage)
            .font(GFont.subheadline.weight(.medium))
            .foregroundStyle(.gInk)
            .padding(.horizontal, GSpacing.lg)
            .padding(.vertical, GSpacing.sm)
            .gLiquidGlass(interactive: false, thin: true)
    }
}

#endif
