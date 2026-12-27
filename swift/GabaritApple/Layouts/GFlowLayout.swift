#if canImport(SwiftUI)
import SwiftUI

public struct GFlowLayout: Layout {
    let spacing: CGFloat

    public init(spacing: CGFloat = 6) { self.spacing = spacing }

    private struct Line {
        var items: [Int] = []
        var width: CGFloat = 0
        var height: CGFloat = 0
    }

    public func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) -> CGSize {
        let lines = arranged(proposal.width ?? .infinity, subviews)
        let height = lines.reduce(0) { $0 + $1.height } + spacing * CGFloat(max(lines.count - 1, 0))
        return CGSize(width: proposal.width ?? lines.map(\.width).max() ?? 0, height: height)
    }

    public func placeSubviews(in bounds: CGRect, proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) {
        var y = bounds.minY
        for line in arranged(bounds.width, subviews) {
            var x = bounds.minX
            for index in line.items {
                let size = subviews[index].sizeThatFits(.unspecified)
                subviews[index].place(at: CGPoint(x: x, y: y + (line.height - size.height) / 2), proposal: ProposedViewSize(size))
                x += size.width + spacing
            }
            y += line.height + spacing
        }
    }

    private func arranged(_ width: CGFloat, _ subviews: Subviews) -> [Line] {
        var lines: [Line] = []
        var current = Line()
        for index in subviews.indices {
            let size = subviews[index].sizeThatFits(.unspecified)
            let next = current.items.isEmpty ? size.width : current.width + spacing + size.width
            // Half a point of tolerance: widths rounded to the pixel would otherwise wrap one item too early.
            if next > width + 0.5, !current.items.isEmpty {
                lines.append(current)
                current = Line(items: [index], width: size.width, height: size.height)
            } else {
                current = Line(items: current.items + [index], width: next, height: max(current.height, size.height))
            }
        }
        if !current.items.isEmpty { lines.append(current) }
        return lines
    }
}
#endif
