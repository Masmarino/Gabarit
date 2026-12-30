package com.masmarino.gabarit

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class GDayCourseTest {
    @Test fun aCurveGoesThroughItsHoursAndStaysBetweenThem() {
        val values = listOf(4f, 9f, 7f, 7f, 2f)
        val course = GDayCourse(values)
        values.forEachIndexed { hour, value -> assertEquals(value, course.at(hour.toFloat()), 0.001f) }
        assertTrue((0..40).all { course.at(it / 10f) in 1.99f..9.01f })
        assertEquals(4f, course.at(-1f), 0f)
        assertEquals("the day ends as it was going", 4f, GDayCourse(listOf(1f, 2f, 3f)).at(3f), 0.001f)
        assertEquals(0f, GDayCourse(emptyList()).at(3f), 0f)
    }

    @Test fun aLabelNeverCoversAnother() {
        val day = GDayCourse(List(24) { -((it - 15) * (it - 15)).toFloat() })
        assertEquals("the edge of a slope is not the bottom of the day", listOf(15), day.written(null, 2.5f))
        assertTrue(day.written(14f, 2.5f).isEmpty())
        assertEquals(listOf(4, 1), GDayCourse(listOf(5f, 3f, 4f, 6f, 9f, 7f)).written(null, 2.5f))
        assertTrue(GDayCourse(listOf(1f, 1f)).written(null, 2.5f).isEmpty())
    }

    @Test fun aTemperatureKeepsItsColour() {
        assertEquals(gTemperatureColor(-10f, true), gTemperatureColor(-40f, true))
        assertEquals(gTemperatureColor(35f, false), gTemperatureColor(48f, false))
        assertTrue(gTemperatureColor(2f, false) != gTemperatureColor(30f, false))
    }
}
