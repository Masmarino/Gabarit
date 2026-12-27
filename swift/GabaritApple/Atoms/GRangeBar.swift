#if canImport(SwiftUI)
import SwiftUI

public struct GRangeBar: View {
    let value: ClosedRange<Double>
    let bounds: ClosedRange<Double>
    let colors: [Color]

    public init(_ value: ClosedRange<Double>, in bounds: ClosedRange<Double>, colors: [Color]) {
        self.value = value
        self.bounds = bounds
        self.colors = colors
    }

    public var body: some View {
        GeometryReader { geometry in
            let span = max(bounds.upperBound - bounds.lowerBound, 1)
            ZStack(alignment: .leading) {
                GControlShape().fill(GColor.track)
                GControlShape()
                    .fill(LinearGradient(colors: colors, startPoint: .leading, endPoint: .trailing))
                    .frame(width: max(6, (value.upperBound - value.lowerBound) / span * geometry.size.width))
                    .offset(x: (value.lowerBound - bounds.lowerBound) / span * geometry.size.width)
            }
        }
        .frame(height: 5)
    }
}
#endif
