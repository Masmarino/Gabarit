#if canImport(SwiftUI)
import SwiftUI

public struct GScrubber: View {
    @Binding var value: Double
    let range: ClosedRange<Double>
    let onEditingChanged: (Bool) -> Void
    @State private var editing = false
    @State private var start: Double?

    public init(value: Binding<Double>, in range: ClosedRange<Double>, onEditingChanged: @escaping (Bool) -> Void = { _ in }) {
        _value = value
        self.range = range
        self.onEditingChanged = onEditingChanged
    }

    public var body: some View {
        GeometryReader { geometry in
            let span = max(range.upperBound - range.lowerBound, .ulpOfOne)
            let fraction = min(1, max(0, (value - range.lowerBound) / span))
            ZStack(alignment: .leading) {
                GControlShape().fill(.white.opacity(editing ? 0.3 : 0.22))
                GControlShape().fill(.white.opacity(editing ? 1 : 0.72))
                    .frame(width: max(editing ? 12 : 7, geometry.size.width * fraction))
            }
            .frame(height: editing ? 12 : 7)
            .frame(maxHeight: .infinity)
            .contentShape(Rectangle())
            .gesture(DragGesture(minimumDistance: 0)
                .onChanged { drag in
                    if start == nil { start = value; editing = true; onEditingChanged(true) }
                    let delta = drag.translation.width / max(geometry.size.width, 1) * span
                    value = min(range.upperBound, max(range.lowerBound, (start ?? value) + delta))
                }
                .onEnded { _ in
                    start = nil
                    editing = false
                    onEditingChanged(false)
                })
            .animation(.spring(response: 0.3, dampingFraction: 0.75), value: editing)
        }
        .frame(height: 22)
    }
}
#endif
