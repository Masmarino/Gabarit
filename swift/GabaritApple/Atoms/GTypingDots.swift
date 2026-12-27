#if canImport(SwiftUI)
import SwiftUI

public struct GTypingDots: View {
    let label: String
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    public init(label: String) {
        self.label = label
    }

    public var body: some View {
        TimelineView(.animation(minimumInterval: 1 / 30, paused: reduceMotion)) { context in
            let t = reduceMotion ? 0 : context.date.timeIntervalSinceReferenceDate
            HStack(spacing: 4) {
                ForEach(0..<3) { i in
                    let wave = (sin(t * 6 - Double(i) * 0.9) + 1) / 2
                    Circle()
                        .fill(GAccentStyle(.accent).opacity(0.35 + 0.65 * wave))
                        .frame(width: 6, height: 6)
                        .offset(y: -3 * wave)
                }
            }
        }
        .frame(height: 12)
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(label)
    }
}

#endif
