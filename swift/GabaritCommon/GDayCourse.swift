import Foundation

/// A day of hourly values, from midnight: what its curve is worth at any moment, and which hours are written on it.
public struct GDayCourse: Equatable, Sendable {
    public let values: [Double]

    public init(_ values: [Double]) { self.values = values }

    /// The value at any moment, in hours: the curve goes through every hour and never beyond its neighbours.
    public func value(at hour: Double) -> Double {
        guard !values.isEmpty else { return 0 }
        let start = min(Int(max(hour, 0)), values.count - 1)
        let a = values[start]
        // The last hour of the day goes on as the one before it.
        let b = start + 1 < values.count ? values[start + 1] : a + goingOn(start)
        let t = min(max(hour - Double(start), 0), 1), t2 = t * t, t3 = t2 * t
        return (2 * t3 - 3 * t2 + 1) * a + (t3 - 2 * t2 + t) * slope(start) + (3 * t2 - 2 * t3) * b + (t3 - t2) * slope(start + 1)
    }

    private func goingOn(_ hour: Int) -> Double { hour > 0 ? values[hour] - values[hour - 1] : 0 }

    private func slope(_ hour: Int) -> Double {
        if hour == 0 { return values.count > 1 ? values[1] - values[0] : 0 }
        if hour >= values.count - 1 { return goingOn(values.count - 1) }
        let before = values[hour] - values[hour - 1], after = values[hour + 1] - values[hour]
        return before * after <= 0 ? 0 : 2 * before * after / (before + after)
    }

    /// Whether the curve turns down at this hour, away from the edges.
    public func isTop(_ hour: Int) -> Bool { values[hour] >= values[hour - 1] && values[hour] >= values[hour + 1] }

    private func isBottom(_ hour: Int) -> Bool { values[hour] <= values[hour - 1] && values[hour] <= values[hour + 1] }

    /// The top and the bottom of the day, away from the edges, from now and from each other by `room` hours.
    public func written(now: Double?, room: Double) -> [Int] {
        guard values.count > 2 else { return [] }
        let inner = 1..<(values.count - 1)
        let highest = inner.max { (values[$0], -$0) < (values[$1], -$1) }
        let lowest = inner.min { (values[$0], -$0) < (values[$1], -$1) }
        var kept: [Int] = []
        for (hour, turns) in [(highest, isTop), (lowest, isBottom)] {
            guard let hour, turns(hour) else { continue }
            let free = now.map { abs(Double(hour) - $0) >= room } ?? true
            if free, kept.allSatisfy({ abs(Double($0 - hour)) >= room }) { kept.append(hour) }
        }
        return kept
    }
}
