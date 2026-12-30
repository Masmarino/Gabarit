import Foundation
import GabaritCommon
import Testing

@Suite struct GWeatherGlanceTests {
    let start = Date(timeIntervalSince1970: 1_798_639_200)
    var glance: GWeatherGlance {
        .init(place: "Paris",
              hours: (0..<3).map { .init(start: start.addingTimeInterval(Double($0) * 3600), temperature: 10 - $0, symbol: "cloud.fill", rain: 0, sky: "", next: "") },
              days: [.init(start: start.addingTimeInterval(-7200), name: "Today", symbol: "", rain: 0, high: 1, low: 0),
                     .init(start: start.addingTimeInterval(30_000), name: "Tomorrow", symbol: "", rain: 0, high: 1, low: 0)])
    }

    @Test func followsTheHours() {
        #expect(glance.hours(from: start.addingTimeInterval(3700)).map(\.temperature) == [9, 8])
        #expect(glance.moments(from: start.addingTimeInterval(60)).count == 4)
        #expect(glance.days(after: start).map(\.name) == ["Tomorrow"])
    }

    @Test func saysNothingOutsideTheForecast() {
        #expect(glance.hours(from: start.addingTimeInterval(3 * 3600)).isEmpty)
        #expect(glance.hours(from: start.addingTimeInterval(-60)).isEmpty)
        #expect(glance.moments(from: start.addingTimeInterval(4 * 3600)).count == 1)
    }
}
