#if canImport(SwiftUI)
import SwiftUI

public struct GSlider: View {
    @Binding var value: Double
    let range: ClosedRange<Double>
    let step: Double?
    let label: String?
    let format: ((Double) -> String)?

    @Environment(\.isEnabled) private var isEnabled
    @State private var dragging = false
    @State private var hovering = false
    @Environment(\.gPointerPreview) private var preview
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    public init(value: Binding<Double>, in range: ClosedRange<Double>, step: Double? = nil, label: String? = nil,
                format: ((Double) -> String)? = nil) {
        _value = value
        self.range = range
        self.step = step
        self.label = label
        self.format = format
    }
    private var lit: Bool { isEnabled && (hovering || preview != nil) }
    private var held: Bool { isEnabled && (dragging || preview == .pressed) }

    private var fraction: Double {
        guard range.upperBound > range.lowerBound else { return 0 }
        return min(max((value - range.lowerBound) / (range.upperBound - range.lowerBound), 0), 1)
    }

    public var body: some View {
        GeometryReader { geometry in
            let knob = Self.knob
            let width = max(geometry.size.width - knob, 1)
            ZStack(alignment: .leading) {
                Capsule().fill(GColor.track.gHollow(0.1)).frame(height: 4).padding(.horizontal, knob / 2)
                Capsule().fill(.gAccent).frame(width: knob / 2 + width * fraction, height: 4).padding(.leading, knob / 2).gGlow(radius: 3)
                handle
                    .frame(width: knob, height: knob)
                    .offset(x: width * fraction)
            }
            .frame(maxHeight: .infinity)
            .contentShape(Rectangle())
            .gesture(DragGesture(minimumDistance: Self.dragStart)
                .onChanged { drag in
                    dragging = true
                    move(to: Double((drag.location.x - knob / 2) / width))
                }
                .onEnded { _ in dragging = false })
        }
        .onHover { hovering = $0 }
        .animation(GAnimation.hover, value: lit)
        .animation(reduceMotion ? nil : GAnimation.bouncy, value: held)
        .frame(height: GControlMetrics.compact - 8)
        .gTouchTarget(height: GControlMetrics.compact - 8)
        .frame(minWidth: 120)
        .opacity(isEnabled ? 1 : GOpacity.disabled)
        .focusable(isEnabled)
        .onKeyPress(.leftArrow) { nudge(-1); return .handled }
        .onKeyPress(.rightArrow) { nudge(1); return .handled }
        .onKeyPress(.downArrow) { nudge(-1); return .handled }
        .onKeyPress(.upArrow) { nudge(1); return .handled }
        .accessibilityElement()
        .accessibilityLabel(label ?? "")
        .accessibilityValue(format?(value) ?? fraction.formatted(.percent.precision(.fractionLength(0))))
        .accessibilityAdjustableAction { direction in nudge(direction == .increment ? 1 : -1) }
    }

    @ViewBuilder private var handle: some View {
        if held {
            let grown = !reduceMotion, side = Self.knob
            Color.clear
                .gLiquidControl(pressed: true)
                .frame(width: grown ? side * 1.7 : side, height: grown ? side * 1.25 : side)
        } else {
            GKnob()
                .overlay { Circle().strokeBorder(lit ? GColor.border : GColor.border.opacity(0.5), lineWidth: 1) }
                .shadow(color: .black.opacity(lit ? 0.22 : 0.15), radius: lit ? 2.5 : 1.5, y: 1)
                .scaleEffect(reduceMotion ? 1 : lit ? 1.06 : 1)
        }
    }

    #if os(macOS)
    private static let knob: CGFloat = 16
    private static let dragStart: CGFloat = 0
    #else
    private static let knob: CGFloat = 24
    // Above zero, a page can still scroll under a finger that lands on the slider.
    private static let dragStart: CGFloat = 2
    #endif

    private func nudge(_ steps: Double) {
        let unit = step ?? (range.upperBound - range.lowerBound) / 20
        value = min(max(value + steps * unit, range.lowerBound), range.upperBound)
    }

    private func move(to fraction: Double) {
        var next = range.lowerBound + min(max(fraction, 0), 1) * (range.upperBound - range.lowerBound)
        if let step, step > 0 { next = range.lowerBound + ((next - range.lowerBound) / step).rounded() * step }
        value = min(max(next, range.lowerBound), range.upperBound)
    }
}
#endif
