import Foundation

/// The weather a widget shows, hour after hour, without its app running.
public struct GWeatherGlance: Codable, Hashable, Sendable {
    public struct Hour: Codable, Hashable, Sendable {
        public var start: Date
        public var temperature: Int
        public var symbol: String
        public var rain: Int
        /// « Raining. », then « Clearing around 8. »; `next` is empty when nobody knows.
        public var sky: String
        public var next: String

        public init(start: Date, temperature: Int, symbol: String, rain: Int, sky: String, next: String) {
            self.start = start
            self.temperature = temperature
            self.symbol = symbol
            self.rain = rain
            self.sky = sky
            self.next = next
        }
    }

    public struct Day: Codable, Hashable, Sendable {
        public var start: Date
        public var name: String
        public var symbol: String
        public var rain: Int
        public var high: Int
        public var low: Int

        public init(start: Date, name: String, symbol: String, rain: Int, high: Int, low: Int) {
            self.start = start
            self.name = name
            self.symbol = symbol
            self.rain = rain
            self.high = high
            self.low = low
        }
    }

    public var place: String
    public var hours: [Hour]
    public var days: [Day]

    public init(place: String, hours: [Hour], days: [Day]) {
        self.place = place
        self.hours = hours
        self.days = days
    }

    /// From the hour in progress on; empty once the forecast has run out.
    public func hours(from date: Date) -> ArraySlice<Hour> {
        guard let current = hours.lastIndex(where: { $0.start <= date }), date < hours[current].start.addingTimeInterval(3600) else { return [] }
        return hours[current...]
    }

    /// The days after the one of `date`.
    public func days(after date: Date) -> [Day] { days.filter { $0.start > date } }

    /// When the widget changes: now, each hour, then the end of the forecast.
    public func moments(from date: Date) -> [Date] {
        let coming = hours(from: date).dropFirst().map(\.start)
        return [date] + coming + (hours(from: date).last.map { [$0.start.addingTimeInterval(3600)] } ?? [])
    }
}
