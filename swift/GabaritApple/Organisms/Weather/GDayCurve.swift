#if canImport(SwiftUI)
import GabaritCommon
import SwiftUI

/// A day in one thick curve: its nights shaded, the rain under it, and now. A finger reads any hour.
public struct GDayCurve: View {
    /// Sunrise or sunset: minutes since midnight, and as written.
    public struct Moment: Equatable, Sendable {
        let minute: Double
        let written: String
        public init(minute: Double, written: String) {
            self.minute = minute
            self.written = written
        }
    }

    let label: String
    let course: GDayCourse
    let scale: ClosedRange<Double>
    let color: (Double) -> Color
    let behind: GDayCourse?
    let rain: [Double]
    let sunrise: Moment?
    let sunset: Moment?
    let now: Double?
    let write: (Double) -> String
    let when: (Int) -> String

    @State private var read: Int?
    @State private var width: CGFloat = 0
    @ScaledMetric(relativeTo: .headline) private var line: CGFloat = 24
    @Environment(\.colorScheme) private var scheme

    private let stroke: CGFloat = 8
    private let shower: CGFloat = 44

    /// One value an hour, from midnight. `now` in minutes since midnight, `rain` from 0 to 1.
    public init(_ label: String, values: [Double], in scale: ClosedRange<Double>, color: @escaping (Double) -> Color,
                behind: [Double]? = nil, rain: [Double] = [], sunrise: Moment? = nil, sunset: Moment? = nil, now: Double? = nil,
                write: @escaping (Double) -> String, when: @escaping (Int) -> String = { "\($0) h" }) {
        self.label = label
        course = GDayCourse(values)
        self.scale = scale
        self.color = color
        self.behind = behind.map(GDayCourse.init)
        self.rain = rain
        self.sunrise = sunrise
        self.sunset = sunset
        self.now = now
        self.write = write
        self.when = when
    }

    public var body: some View {
        VStack(spacing: 8) {
            GeometryReader { geometry in
                let size = geometry.size
                ZStack(alignment: .topLeading) {
                    nights(size)
                    bars(size)
                    curve
                    values(size)
                }
                .contentShape(.rect)
                .onContinuousHover { phase in
                    if case .active(let place) = phase { readAt(place.x) } else { readAt(nil) }
                }
                #if canImport(UIKit)
                .gesture(GHeldFinger { readAt($0) })
                #endif
            }
            .onGeometryChange(for: CGFloat.self) { $0.size.width } action: { width = $0 }
            HStack(spacing: 0) {
                ForEach([0, 6, 12, 18], id: \.self) { hour in
                    Text(when(hour)).frame(maxWidth: .infinity, alignment: .leading)
                }
            }
            .font(GFont.caption.monospacedDigit())
            .foregroundStyle(GColor.textSecondary)
        }
        .sensoryFeedback(.selection, trigger: read) { _, new in new != nil }
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(label)
    }

    // MARK: Places

    private var above: CGFloat { line + 34 }
    private var below: CGFloat { rain.contains { $0 >= 0.05 } ? shower + 8 : 18 }

    private func top(_ value: Double, _ height: CGFloat) -> CGFloat {
        let span = max(scale.upperBound - scale.lowerBound, 0.001)
        let share = min(max((value - scale.lowerBound) / span, 0), 1)
        return above + (1 - share) * (height - above - below)
    }

    /// The height of the rain around an hour, its label included.
    private func shower(_ hour: Int) -> CGFloat {
        let near = (hour - 1...hour + 1).filter(rain.indices.contains).map { rain[$0] }.max() ?? 0
        return near * shower + (near >= 0.2 ? 18 : 0)
    }

    private func readAt(_ x: CGFloat?) {
        read = x.flatMap { x in
            course.values.isEmpty ? nil : min(max(Int((x / max(width, 1) * 24).rounded()), 0), course.values.count - 1)
        }
    }

    // MARK: Drawing

    @ViewBuilder private func nights(_ size: CGSize) -> some View {
        if let sunrise { night(from: 0, to: sunrise.minute, sunrise.written, .topTrailing, "sunrise.fill", size) }
        if let sunset { night(from: sunset.minute, to: 1440, sunset.written, .topLeading, "sunset.fill", size) }
    }

    private func night(from: Double, to: Double, _ written: String, _ corner: Alignment, _ symbol: String, _ size: CGSize) -> some View {
        RoundedRectangle(cornerRadius: GRadius.md, style: .continuous)
            .fill(GColor.textPrimary.opacity(0.05))
            .overlay(alignment: corner) {
                Label {
                    Text(written)
                } icon: {
                    Image(systemName: symbol).foregroundStyle(scheme == .dark ? GWeatherInk.sunOnDark : GWeatherInk.sun)
                }
                .labelStyle(.titleAndIcon)
                .font(GFont.caption.monospacedDigit())
                .foregroundStyle(GColor.textSecondary)
                .lineLimit(1)
                .minimumScaleFactor(0.6)
                .padding(8)
            }
            .frame(width: max(0, (to - from) / 1440 * size.width))
            .offset(x: from / 1440 * size.width)
    }

    private func bars(_ size: CGSize) -> some View {
        let step = size.width / 24
        let most = rain.indices.max { rain[$0] < rain[$1] }
        return ZStack(alignment: .topLeading) {
            ForEach(rain.indices.filter { rain[$0] >= 0.05 }, id: \.self) { hour in
                let height = max(3, min(rain[hour], 1) * shower)
                UnevenRoundedRectangle(topLeadingRadius: 3, topTrailingRadius: 3)
                    .fill(wet.opacity(0.55))
                    .frame(width: step * 0.64, height: height)
                    .offset(x: (Double(hour) + 0.18) * step, y: size.height - height)
            }
            if let most, rain[most] >= 0.2 {
                Text("\(Int((rain[most] * 100).rounded())) %")
                    .font(GFont.caption.weight(.semibold).monospacedDigit())
                    .foregroundStyle(wet)
                    .fixedSize()
                    .position(x: min(max((Double(most) + 0.5) * step, 18), size.width - 18), y: size.height - rain[most] * shower - 11)
            }
        }
    }

    private var wet: Color { scheme == .dark ? GWeatherInk.rainOnDark : GWeatherInk.rain }

    private var curve: some View {
        Canvas { context, size in
            func place(_ course: GDayCourse, _ x: CGFloat) -> CGPoint {
                CGPoint(x: x, y: top(course.value(at: x / size.width * 24), size.height))
            }
            func path(_ course: GDayCourse, from: CGFloat, to: CGFloat) -> Path {
                Path { path in
                    path.move(to: place(course, from))
                    for x in stride(from: from + 2, to: to, by: 2) { path.addLine(to: place(course, x)) }
                    path.addLine(to: place(course, to))
                }
            }
            if let behind {
                context.stroke(path(behind, from: 0, to: size.width), with: .color(GColor.textPrimary.opacity(0.35)), lineWidth: 2)
            }
            guard !course.values.isEmpty, size.width > stroke else { return }
            // The colour follows the value, moment after moment.
            let stops = (0...48).map { Gradient.Stop(color: color(course.value(at: Double($0) / 2)), location: Double($0) / 48) }
            context.stroke(path(course, from: stroke / 2, to: size.width - stroke / 2),
                           with: .linearGradient(Gradient(stops: stops), startPoint: .zero, endPoint: CGPoint(x: size.width, y: 0)),
                           style: StrokeStyle(lineWidth: stroke, lineCap: .round, lineJoin: .round))
        }
    }

    @ViewBuilder private func values(_ size: CGSize) -> some View {
        let hour = now.map { $0 / 60 }
        // The hours a label needs on each side.
        let room = max(2.5, 44 / max(size.width / 24, 1))
        if read == nil {
            ForEach(course.written(now: hour, room: room), id: \.self) { at in
                let y = top(course.values[at], size.height)
                let under = !course.isTop(at)
                // In the hollow of the curve, the value is written under it or not at all.
                if !under || y + line + 12 <= size.height - shower(at) {
                    written(write(course.values[at]), Double(at), y + (under ? line / 2 + 10 : -line / 2 - 10), GColor.textPrimary, size)
                }
            }
        }
        if !course.values.isEmpty, let at = read.map(Double.init) ?? hour {
            let value = course.value(at: at), y = top(value, size.height)
            let ink = read == nil ? GColor.accentText : GColor.textPrimary
            let text = read.map { "\(when($0)), \(write(value))" } ?? write(value)
            written(text, at, y - line / 2 - 14, ink, size)
            Circle()
                .fill(GColor.background)
                .strokeBorder(read == nil ? GColor.accent : GColor.textPrimary, lineWidth: 4)
                .frame(width: 20, height: 20)
                .position(x: min(max(at / 24 * size.width, 10), size.width - 10), y: y)
        }
    }

    private func written(_ text: String, _ hour: Double, _ y: CGFloat, _ ink: Color, _ size: CGSize) -> some View {
        let half: CGFloat = text.count > 5 ? 48 : 20
        return Text(text)
            .font(GFont.headline.monospacedDigit())
            .foregroundStyle(ink)
            .fixedSize()
            .position(x: min(max(hour / 24 * size.width, half), max(half, size.width - half)), y: y)
    }
}

#if canImport(UIKit)
/// Where a finger is held, then nil when it leaves. The system's long press lets the page scroll under a finger that slides at once.
private struct GHeldFinger: UIGestureRecognizerRepresentable {
    let moved: (CGFloat?) -> Void

    func makeCoordinator(converter: CoordinateSpaceConverter) -> Coordinator { Coordinator() }

    func makeUIGestureRecognizer(context: Context) -> UILongPressGestureRecognizer {
        let press = UILongPressGestureRecognizer()
        press.minimumPressDuration = 0.15
        press.delegate = context.coordinator
        return press
    }

    func handleUIGestureRecognizerAction(_ press: UILongPressGestureRecognizer, context: Context) {
        switch press.state {
        case .began, .changed: moved(context.converter.localLocation.x)
        default: moved(nil)
        }
    }

    final class Coordinator: NSObject, UIGestureRecognizerDelegate {
        /// Once a finger is held, neither the page nor the way back moves under it.
        func gestureRecognizer(_ recognizer: UIGestureRecognizer, shouldRecognizeSimultaneouslyWith other: UIGestureRecognizer) -> Bool {
            !(other is UIPanGestureRecognizer)
        }
    }
}
#endif
#endif
