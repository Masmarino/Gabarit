package com.masmarino.gabarit

import kotlin.math.abs

/** A day of hourly values, from midnight: what its curve is worth at any moment, and which hours are written on it. */
internal class GDayCourse(val values: List<Float>) {
    /** The value at any moment, in hours: the curve goes through every hour and never beyond its neighbours. */
    fun at(hour: Float): Float {
        if (values.isEmpty()) return 0f
        val start = hour.coerceAtLeast(0f).toInt().coerceAtMost(values.lastIndex)
        val a = values[start]
        // The last hour of the day goes on as the one before it.
        val b = values.getOrNull(start + 1) ?: (a + goingOn(start))
        val t = (hour - start).coerceIn(0f, 1f)
        val (t2, t3) = t * t to t * t * t
        return (2 * t3 - 3 * t2 + 1) * a + (t3 - 2 * t2 + t) * slope(start) + (3 * t2 - 2 * t3) * b + (t3 - t2) * slope(start + 1)
    }

    private fun goingOn(hour: Int) = if (hour > 0) values[hour] - values[hour - 1] else 0f

    private fun slope(hour: Int): Float {
        if (hour == 0) return if (values.size > 1) values[1] - values[0] else 0f
        if (hour >= values.lastIndex) return goingOn(values.lastIndex)
        val (before, after) = values[hour] - values[hour - 1] to values[hour + 1] - values[hour]
        return if (before * after <= 0) 0f else 2 * before * after / (before + after)
    }

    /** Whether the curve turns down at this hour, away from the edges. */
    fun isTop(hour: Int) = values[hour] >= values[hour - 1] && values[hour] >= values[hour + 1]

    private fun isBottom(hour: Int) = values[hour] <= values[hour - 1] && values[hour] <= values[hour + 1]

    /** The top and the bottom of the day, away from the edges, from now and from each other by `room` hours. */
    fun written(now: Float?, room: Float): List<Int> {
        if (values.size < 3) return emptyList()
        val inner = 1 until values.lastIndex
        val kept = mutableListOf<Int>()
        val (top, bottom) = inner.maxBy { values[it] } to inner.minBy { values[it] }
        for (hour in listOfNotNull(top.takeIf(::isTop), bottom.takeIf(::isBottom))) {
            if ((now == null || abs(hour - now) >= room) && kept.all { abs(it - hour) >= room }) kept += hour
        }
        return kept
    }
}
