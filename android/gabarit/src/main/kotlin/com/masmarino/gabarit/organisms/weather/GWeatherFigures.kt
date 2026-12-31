package com.masmarino.gabarit

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.geometry.RoundRect
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.clipPath
import androidx.compose.ui.graphics.drawscope.rotate
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

/** Where a measure stands. Shares go from 0 to 1. */
sealed interface GWeatherGauge {
    data class Level(val share: Float) : GWeatherGauge
    /** The same, in the colour of water. */
    data class Water(val share: Float) : GWeatherGauge
    /** On the scale of the harm of the sun. */
    data class Harm(val share: Float) : GWeatherGauge
    /** The sun between its rise and its set in the day, and the time it is. */
    data class Daylight(val rise: Float, val set: Float, val now: Float?) : GWeatherGauge
    /** Where the wind blows to, in degrees from the north. */
    data class Wind(val angle: Float) : GWeatherGauge
}

data class GWeatherFigure(val title: String, val value: String, val note: String, val gauge: GWeatherGauge? = null)

/** From none to extreme. */
private val harm = listOf(Color(0xFF53B56A), Color(0xFFF0C53A), Color(0xFFEE8434), Color(0xFFD5455B), Color(0xFF8C55C9))

/** Measures in a grid: each one on its card, with a word and a gauge to understand it. */
@Composable
fun GWeatherFigures(figures: List<GWeatherFigure>, columns: Int, modifier: Modifier = Modifier) {
    val count = columns.coerceAtLeast(1)
    Column(modifier.fillMaxWidth(), Arrangement.spacedBy(10.dp)) {
        for (row in figures.chunked(count)) Row(Modifier.height(IntrinsicSize.Max), Arrangement.spacedBy(10.dp)) {
            for (index in 0 until count) row.getOrNull(index)?.let { Cell(it, Modifier.weight(1f).fillMaxHeight()) } ?: Spacer(Modifier.weight(1f))
        }
    }
}

@Composable
private fun Cell(figure: GWeatherFigure, modifier: Modifier) {
    val colors = G.colors
    val sizes = GWeatherSizes.current()
    val detail = G.type.subheadline.copy(fontSize = sizes.detail.sp)
    Box(modifier.gGlassCard(RoundedCornerShape(GRadius.lg)).semantics(mergeDescendants = true) {}) {
        (figure.gauge as? GWeatherGauge.Wind)?.let { Compass(it.angle, Modifier.align(Alignment.TopEnd).padding(11.dp)) }
        Column(Modifier.fillMaxHeight().padding(start = 14.dp, end = 14.dp, top = 12.dp, bottom = 14.dp), Arrangement.spacedBy(2.dp)) {
            Text(figure.title, style = detail, color = colors.textSecondary, maxLines = 1)
            Text(figure.value, style = G.type.title3.copy(fontSize = sizes.figure.sp), color = colors.textPrimary, maxLines = 1, overflow = TextOverflow.Ellipsis)
            Text(figure.note, style = detail, color = colors.textSecondary, maxLines = 1, overflow = TextOverflow.Ellipsis)
            figure.gauge?.takeIf { it !is GWeatherGauge.Wind }?.let { Spacer(Modifier.weight(1f)); Track(it) }
        }
    }
}

@Composable
private fun Track(gauge: GWeatherGauge) {
    val ink = G.colors.textPrimary
    val quiet = G.colors.textSecondary
    val (water, night, sun) = Triple(GSky.Rain.color, GSky.Night.color, GSky.Sun.color)
    Canvas(Modifier.padding(top = 9.dp).fillMaxWidth().height(5.dp)) {
        val bar = Path().apply { addRoundRect(RoundRect(Rect(Offset.Zero, size), CornerRadius(size.height / 2))) }
        fun level(share: Float, color: Color) {
            drawPath(bar, ink.copy(alpha = 0.1f))
            drawRoundRect(color, size = Size(size.width * share.coerceIn(0f, 1f), size.height), cornerRadius = CornerRadius(size.height / 2))
        }
        when (gauge) {
            is GWeatherGauge.Level -> level(gauge.share, quiet)
            is GWeatherGauge.Water -> level(gauge.share, water)
            is GWeatherGauge.Harm -> { drawPath(bar, Brush.horizontalGradient(harm)); knob(gauge.share, ink) }
            is GWeatherGauge.Daylight -> {
                val rise = gauge.rise.coerceIn(0f, 1f)
                clipPath(bar) {
                    drawRect(night)
                    drawRect(sun, Offset(size.width * rise, 0f), Size(size.width * (gauge.set.coerceIn(0f, 1f) - rise).coerceAtLeast(0f), size.height))
                }
                gauge.now?.let { knob(it, ink) }
            }
            is GWeatherGauge.Wind -> Unit
        }
    }
}

private fun DrawScope.knob(share: Float, ink: Color) {
    val radius = 5.5.dp.toPx()
    val center = Offset(radius + (size.width - 2 * radius) * share.coerceIn(0f, 1f), size.height / 2)
    drawCircle(ink, radius, center)
    drawCircle(Color.White, radius - 2.dp.toPx(), center)
}

@Composable
private fun Compass(angle: Float, modifier: Modifier) {
    val ink = G.colors.textPrimary
    val quiet = G.colors.textSecondary
    Canvas(modifier.size(38.dp)) {
        fun at(x: Float, y: Float) = center + Offset(x.dp.toPx(), y.dp.toPx())
        drawCircle(ink.copy(alpha = 0.05f))
        for (side in 0 until 4) rotate(side * 90f) { drawLine(quiet, at(0f, -16f), at(0f, -13f), 1.4.dp.toPx(), StrokeCap.Round) }
        rotate(angle) {
            drawPath(Path().apply {
                moveTo(at(0f, -10f)); lineTo(at(5.4f, 7.5f)); lineTo(at(0f, 3.8f)); lineTo(at(-5.4f, 7.5f)); close()
            }, ink)
        }
    }
}

private fun Path.moveTo(point: Offset) = moveTo(point.x, point.y)
private fun Path.lineTo(point: Offset) = lineTo(point.x, point.y)
