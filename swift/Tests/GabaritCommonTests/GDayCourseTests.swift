import Testing
@testable import GabaritCommon

@Suite struct GDayCourseTests {
    @Test func aCurveGoesThroughItsHoursAndStaysBetweenThem() {
        let values = [4.0, 9, 7, 7, 2]
        let course = GDayCourse(values)
        for (hour, value) in values.enumerated() { #expect(course.value(at: Double(hour)) == value) }
        #expect((0...40).allSatisfy { (1.99...9.01).contains(course.value(at: Double($0) / 10)) })
        #expect(course.value(at: 2.5) == 7)
        #expect(course.value(at: -1) == 4)
        #expect(GDayCourse([1, 2, 3]).value(at: 3) == 4, "the day ends as it was going")
        #expect(GDayCourse([]).value(at: 3) == 0)
    }

    @Test func aLabelNeverCoversAnother() {
        let day = GDayCourse((0..<24).map { -Double(($0 - 15) * ($0 - 15)) })
        #expect(day.written(now: nil, room: 2.5) == [15], "the edge of a slope is not the bottom of the day")
        #expect(day.written(now: 14, room: 2.5).isEmpty)
        #expect(GDayCourse([5, 3, 4, 6, 9, 7]).written(now: nil, room: 2.5) == [4, 1])
        #expect(GDayCourse([1, 1]).written(now: nil, room: 2.5).isEmpty)
    }
}
