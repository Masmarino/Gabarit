#if canImport(SwiftUI)
import SwiftUI

public struct GStepper: View {
    let title: String
    @Binding var value: Int
    let range: ClosedRange<Int>
    @ScaledMetric(relativeTo: .body) private var glyph: CGFloat = 11

    public init(_ title: String, value: Binding<Int>, in range: ClosedRange<Int>) {
        self.title = title
        _value = value
        self.range = range
    }

    public var body: some View {
        HStack(spacing: 12) {
            Text(title).font(GFont.body).foregroundStyle(GColor.textPrimary)
            Spacer(minLength: 12)
            HStack(spacing: 0) {
                step("minus", by: -1).disabled(value <= range.lowerBound)
                Rectangle().fill(GColor.hairline).frame(width: 1)
                Text(value, format: .number).font(GFont.body.monospacedDigit()).foregroundStyle(GColor.textPrimary)
                    .frame(minWidth: 40)
                Rectangle().fill(GColor.hairline).frame(width: 1)
                step("plus", by: 1).disabled(value >= range.upperBound)
            }
            .frame(minHeight: GControlMetrics.compact)
            .clipShape(Capsule())
            .gLiquidControl()
            .fixedSize()
            .gDimmedWhenDisabled()
        }
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(title)
        .accessibilityValue(value.formatted())
        .accessibilityAdjustableAction { direction in
            move(by: direction == .increment ? 1 : -1)
        }
    }

    private func move(by delta: Int) {
        value = min(max(value + delta, range.lowerBound), range.upperBound)
    }

    private func step(_ symbol: String, by delta: Int) -> some View {
        Button { move(by: delta) } label: {
            Image(systemName: symbol).font(.system(size: glyph, weight: .semibold)).foregroundStyle(GColor.textPrimary)
                .frame(width: GControlMetrics.compact + 8, height: GControlMetrics.compact)
                .contentShape(Rectangle())
                .gTouchTarget(height: GControlMetrics.compact)
        }
        .buttonStyle(GPressStyle())
    }
}
#endif
