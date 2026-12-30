package com.masmarino.gabarit

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.input.pointer.changedToUpIgnoreConsumed
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.input.pointer.positionChange
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.text.drawText
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.unit.dp
import kotlin.math.abs
import kotlin.math.roundToInt

/** Sunrise or sunset: minutes since midnight, and as written. */
data class GDayMoment(val minute: Float, val written: String)

private val Rain = Color(0xFF257DE0)
private val RainOnDark = Color(0xFF5DB1FF)

/**
 * A day in one thick curve: its nights shaded, the rain under it, and now. A finger held on it reads any hour.
 * One value an hour, from midnight; `now` in minutes since midnight, `rain` from 0 to 1. `modifier` gives the height.
 */
@Composable
fun GDayCurve(
    description: String,
    values: List<Float>,
    scale: ClosedFloatingPointRange<Float>,
    color: (Float) -> Color,
    write: (Float) -> String,
    modifier: Modifier = Modifier,
    behind: List<Float>? = null,
    rain: List<Float> = emptyList(),
    sunrise: GDayMoment? = null,
    sunset: GDayMoment? = null,
    now: Float? = null,
    hour: (Int) -> String = { "$it h" },
) {
    val colors = G.colors
    val measurer = rememberTextMeasurer()
    val course = remember(values) { GDayCourse(values) }
    val second = remember(behind) { behind?.let(::GDayCourse) }
    var read by remember { mutableStateOf<Int?>(null) }
    val haptics = LocalHapticFeedback.current
    val last by rememberUpdatedState(values.lastIndex)
    val strong = G.type.headline
    val small = G.type.caption
    val wet = if (G.isDark) RainOnDark else Rain
    Column(modifier.clearAndSetSemantics { contentDescription = description }, verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Canvas(Modifier.fillMaxWidth().weight(1f).pointerInput(Unit) {
            awaitEachGesture {
                val down = awaitFirstDown(requireUnconsumed = false)
                // A short hold first, so that the page still scrolls under a finger that slides at once.
                val left = withTimeoutOrNull(120) {
                    while (true) {
                        val change = awaitPointerEvent().changes.firstOrNull { it.id == down.id } ?: break
                        if (change.changedToUpIgnoreConsumed() || change.isConsumed || abs((change.position - down.position).y) > viewConfiguration.touchSlop) break
                    }
                }
                if (left != null || last < 0) return@awaitEachGesture
                fun readAt(x: Float) {
                    val at = (x / size.width * 24).roundToInt().coerceIn(0, last)
                    if (at != read) haptics.performHapticFeedback(HapticFeedbackType.SegmentTick)
                    read = at
                }
                readAt(down.position.x)
                try {
                    while (true) {
                        val change = awaitPointerEvent().changes.firstOrNull { it.id == down.id } ?: break
                        if (change.changedToUpIgnoreConsumed()) break
                        if (change.positionChange() != Offset.Zero) change.consume()
                        readAt(change.position.x)
                    }
                } finally {
                    read = null
                }
            }
        }) {
            val line = measurer.measure("0", strong).size.height.toFloat()
            val showers = rain.any { it >= 0.05f }
            val above = line + 34.dp.toPx()
            val below = if (showers) 52.dp.toPx() else 18.dp.toPx()
            fun top(value: Float): Float {
                val share = ((value - scale.start) / (scale.endInclusive - scale.start).coerceAtLeast(0.001f)).coerceIn(0f, 1f)
                return above + (1 - share) * (size.height - above - below)
            }
            fun write(text: TextLayoutResult, center: Float, y: Float, ink: Color) =
                drawText(text, ink, Offset((center - text.size.width / 2).coerceIn(0f, (size.width - text.size.width).coerceAtLeast(0f)), y))

            val night = colors.textPrimary.copy(alpha = 0.05f)
            fun shade(from: Float, to: Float, moment: GDayMoment, atEnd: Boolean) {
                val (left, right) = from / 1440 * size.width to to / 1440 * size.width
                drawRoundRect(night, Offset(left, 0f), Size(right - left, size.height), CornerRadius(GRadius.md.toPx()))
                val text = measurer.measure(moment.written, small)
                val icon = 16.dp.toPx()
                val width = icon + 4.dp.toPx() + text.size.width
                val x = if (atEnd) right - 8.dp.toPx() - width else left + 8.dp.toPx()
                weatherSymbol(if (atEnd) "sunrise.fill" else "sunset.fill", Offset(x, 8.dp.toPx() + (text.size.height - icon) / 2), icon, Color.White)
                drawText(text, colors.textSecondary, Offset(x + icon + 4.dp.toPx(), 8.dp.toPx()))
            }
            sunrise?.let { shade(0f, it.minute, it, true) }
            sunset?.let { shade(it.minute, 1440f, it, false) }

            val step = size.width / 24
            val shower = 44.dp.toPx()
            rain.forEachIndexed { at, share ->
                if (share < 0.05f) return@forEachIndexed
                val height = (share.coerceAtMost(1f) * shower).coerceAtLeast(3.dp.toPx())
                drawRoundRect(wet.copy(alpha = 0.55f), Offset((at + 0.18f) * step, size.height - height), Size(step * 0.64f, height), CornerRadius(2.dp.toPx()))
            }
            rain.indices.maxByOrNull { rain[it] }?.takeIf { rain[it] >= 0.2f }?.let { at ->
                val text = measurer.measure("${(rain[at] * 100).roundToInt()} %", small.copy(fontWeight = FontWeight.SemiBold))
                write(text, (at + 0.5f) * step, size.height - rain[at] * shower - text.size.height - 3.dp.toPx(), wet)
            }

            second?.let { trace(it, 0f, ::top, Brush.linearGradient(listOf(colors.textSecondary, colors.textSecondary)), 2.dp.toPx(), 0.6f) }
            if (values.isEmpty()) return@Canvas
            // The colour follows the value, moment after moment.
            val stops = Array(49) { it / 48f to color(course.at(it / 2f)) }
            trace(course, 4.dp.toPx(), ::top, Brush.horizontalGradient(*stops), 8.dp.toPx(), 1f)

            val current = now?.let { it / 60 }
            val gap = 10.dp.toPx()
            // The hours a label needs on each side.
            val room = maxOf(2.5f, 44.dp.toPx() / step)
            if (read == null) course.written(current, room).forEach { at ->
                val y = top(values[at])
                val under = !course.isTop(at)
                val near = (at - 1..at + 1).maxOf { rain.getOrElse(it) { 0f } }
                // In the hollow of the curve, the value is written under it or not at all.
                if (under && y + gap + line > size.height - near * shower - (if (near >= 0.2f) 18.dp.toPx() else 0f)) return@forEach
                write(measurer.measure(write(values[at]), strong), at / 24f * size.width, if (under) y + gap else y - gap - line, colors.textPrimary)
            }
            val at = read?.toFloat() ?: current ?: return@Canvas
            val (value, ink) = course.at(at) to if (read == null) colors.accentText else colors.textPrimary
            val center = Offset((at / 24 * size.width).coerceIn(gap, size.width - gap), top(value))
            val text = read?.let { "${hour(it)}, ${write(value)}" } ?: write(value)
            write(measurer.measure(text, strong), at / 24 * size.width, center.y - 14.dp.toPx() - line, ink)
            drawCircle(colors.background, 9.dp.toPx(), center)
            drawCircle(if (read == null) colors.accent else colors.textPrimary, 8.dp.toPx(), center, style = Stroke(4.dp.toPx()))
        }
        Row {
            for (at in 0 until 24 step 6) Text(hour(at), style = small, color = colors.textSecondary, maxLines = 1, modifier = Modifier.weight(1f))
        }
    }
}

private fun DrawScope.trace(course: GDayCourse, inset: Float, top: (Float) -> Float, brush: Brush, width: Float, alpha: Float) {
    val path = Path()
    val points = 144
    for (i in 0..points) {
        val x = inset + (size.width - 2 * inset) * i / points
        val y = top(course.at(x / size.width * 24))
        if (i == 0) path.moveTo(x, y) else path.lineTo(x, y)
    }
    drawPath(path, brush, alpha, Stroke(width, cap = StrokeCap.Round, join = StrokeJoin.Round))
}
