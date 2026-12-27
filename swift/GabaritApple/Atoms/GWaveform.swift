#if canImport(SwiftUI)
import SwiftUI

public struct GWaveform: View {
    let levels: [UInt8]
    let progress: Double
    let played: Color
    let rest: Color
    let bars: Int

    public init(levels: [UInt8], progress: Double = 0, played: Color, rest: Color, bars: Int = 40) {
        self.levels = levels
        self.progress = progress
        self.played = played
        self.rest = rest
        self.bars = bars
    }

    public var body: some View {
        Canvas { context, size in
            let drawn = Self.resampled(levels, count: bars)
            let step = size.width / CGFloat(max(drawn.count, 1))
            for (index, level) in drawn.enumerated() {
                let height = max(3, size.height * CGFloat(level) / 255)
                let rect = CGRect(x: CGFloat(index) * step + step * 0.2, y: (size.height - height) / 2, width: max(1.5, step * 0.6), height: height)
                let heard = Double(index) / Double(max(drawn.count, 1)) < progress
                context.fill(Path(roundedRect: rect, cornerRadius: rect.width / 2), with: .color(heard ? played : rest))
            }
        }
        .accessibilityHidden(true)
    }

    nonisolated static func resampled(_ levels: [UInt8], count: Int) -> [UInt8] {
        guard !levels.isEmpty else { return Array(repeating: 20, count: count) }
        return (0..<count).map { index in
            let lower = index * levels.count / count, upper = max(lower + 1, (index + 1) * levels.count / count)
            return levels[min(lower, levels.count - 1)..<min(upper, levels.count)].max() ?? 0
        }
    }
}

public struct GLevelBars: View {
    let levels: [Double]
    let progress: Double?
    let played: Color
    let rest: Color

    public init(levels: [Double], progress: Double?, played: Color, rest: Color) {
        self.levels = levels
        self.progress = progress
        self.played = played
        self.rest = rest
    }

    public var body: some View {
        HStack(spacing: 2) {
            ForEach(levels.indices, id: \.self) { i in
                let heard = progress.map { (Double(i) + 0.5) / Double(levels.count) <= $0 } ?? false
                GControlShape().fill(heard ? played : rest).frame(width: 3, height: 4 + levels[i] * 20)
            }
        }
        .frame(height: 26)
        .accessibilityHidden(true)
    }
}

public struct GVoiceMark: View {
    let small: Bool

    public init(small: Bool = false) { self.small = small }

    public var body: some View {
        HStack(spacing: 1.5) {
            ForEach([0.5, 1.0, 0.7], id: \.self) { h in
                GControlShape().fill(.white).frame(width: 2, height: (small ? 6 : 8) * h)
            }
        }
        .padding(.horizontal, small ? 4 : 5)
        .frame(height: small ? 11 : 13)
        .background(GColor.success, in: GControlShape())
        .shadow(color: .black.opacity(0.25), radius: 2, y: 1)
        .accessibilityHidden(true)
    }
}

public struct GRecordingDot: View {
    public init() {}

    public var body: some View {
        Circle().fill(Color.red).frame(width: 9, height: 9)
            .phaseAnimator([1.0, 0.3]) { dot, opacity in dot.opacity(opacity) } animation: { _ in .easeInOut(duration: 0.6) }
            .accessibilityHidden(true)
    }
}
#endif
