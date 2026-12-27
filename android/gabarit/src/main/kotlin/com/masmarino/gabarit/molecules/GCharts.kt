package com.masmarino.gabarit

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.gestures.detectHorizontalDragGestures
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

private fun gSmoothCurve(points: List<Offset>): Path = Path().apply {
    moveTo(points[0].x, points[0].y)
    for (i in 1 until points.size) {
        val (a, b) = points[i - 1] to points[i]
        cubicTo((a.x + b.x) / 2, a.y, (a.x + b.x) / 2, b.y, b.x, b.y)
    }
}

/** A curve from edge to edge, washed below: `values` between `low` and `low + span`, `top` its colour high up, `bottom` low down. */
@Composable
fun GAreaChart(values: List<Float>, low: Float, span: Float, top: Color, bottom: Color, modifier: Modifier = Modifier) {
    Canvas(modifier) {
        val step = size.width / (values.size - 1)
        val curve = gSmoothCurve(values.mapIndexed { i, v -> Offset(i * step, size.height * (1 - (v - low) / span)) })
        val area = Path().apply { addPath(curve); lineTo(size.width, size.height); lineTo(0f, size.height); close() }
        drawPath(area, Brush.verticalGradient(listOf(top.copy(alpha = 0.25f), top.copy(alpha = 0.02f))))
        drawPath(curve, Brush.verticalGradient(listOf(top, bottom)), style = Stroke(2.5.dp.toPx(), cap = StrokeCap.Round))
    }
}

/** Plain bars, one per value (0 to 100), stronger from `strong` up. */
@Composable
fun GBarChart(values: List<Int>, color: Color, modifier: Modifier = Modifier, strong: Int = 30) {
    Canvas(modifier) {
        val width = size.width / values.size
        values.forEachIndexed { i, value ->
            val height = size.height * value / 100f
            drawRect(color.copy(alpha = if (value >= strong) 0.9f else 0.4f), Offset(i * width + width * 0.2f, size.height - height), Size(width * 0.6f, height))
        }
    }
}

/** A curve, or `bars`; a touch chooses a column. `second`: another curve, dashed; `now`: where the present is, in columns. */
@Composable
fun GMeasureChart(values: List<Double>, range: ClosedFloatingPointRange<Double>, color: Color, selected: Int?, onSelect: (Int?) -> Unit,
                  modifier: Modifier = Modifier, bars: Boolean = false, second: List<Double>? = null, now: Float? = null, past: (Int) -> Boolean = { false }) {
    val colors = G.colors
    val n = values.size
    // The gestures do not start again with each choice: they read the column chosen at that moment.
    val current by rememberUpdatedState(selected)
    val choose by rememberUpdatedState(onSelect)
    fun column(x: Float, width: Float) = (x / width * n).toInt().coerceIn(0, n - 1)
    Canvas(modifier
        .pointerInput(n) { detectTapGestures { point -> column(point.x, size.width.toFloat()).let { choose(if (current == it) null else it) } } }
        // Sideways only: up and down, the page scrolls.
        .pointerInput(n) { detectHorizontalDragGestures { change, _ -> choose(column(change.position.x, size.width.toFloat())) } }) {
        val step = size.width / n
        val span = (range.endInclusive - range.start).takeIf { it > 0 } ?: 1.0
        fun y(v: Double) = (size.height * (1 - (v - range.start) / span)).toFloat().coerceIn(0f, size.height)
        for (k in 0..3) {
            val line = size.height * k / 3f
            drawLine(colors.hairline, Offset(0f, line), Offset(size.width, line), 1f)
        }
        if (bars) {
            values.forEachIndexed { i, v ->
                drawRoundRect(color.copy(alpha = if (past(i)) 0.35f else 0.85f), Offset(i * step + step * 0.15f, y(v)), Size(step * 0.7f, size.height - y(v)),
                    CornerRadius(3.dp.toPx()))
            }
        } else {
            val points = values.mapIndexed { i, v -> Offset(i * step + step / 2, y(v)) }
            val curve = gSmoothCurve(points)
            val area = Path().apply { addPath(curve); lineTo(points.last().x, size.height); lineTo(points[0].x, size.height); close() }
            drawPath(area, Brush.verticalGradient(listOf(color.copy(alpha = 0.28f), color.copy(alpha = 0.02f))))
            if (second != null) {
                val line = Path().apply { second.forEachIndexed { i, v -> (i * step + step / 2).let { if (i == 0) moveTo(it, y(v)) else lineTo(it, y(v)) } } }
                drawPath(line, colors.textSecondary.copy(alpha = 0.6f), style = Stroke(1.5.dp.toPx(), pathEffect = PathEffect.dashPathEffect(floatArrayOf(12f, 9f))))
            }
            drawPath(curve, color, style = Stroke(2.5.dp.toPx(), cap = StrokeCap.Round))
        }
        if (now != null) drawLine(colors.textSecondary.copy(alpha = 0.5f), Offset(now * step, 0f), Offset(now * step, size.height), 1.dp.toPx(),
            pathEffect = PathEffect.dashPathEffect(floatArrayOf(9f, 9f)))
        if (selected != null) {
            val x = selected * step + step / 2
            drawLine(colors.textPrimary.copy(alpha = 0.5f), Offset(x, 0f), Offset(x, size.height), 1.dp.toPx())
            if (!bars) drawCircle(color, 5.dp.toPx(), Offset(x, y(values[selected])))
        }
    }
}

/** A card of figures: a small heading (`GDetailHeading`), then what it details. */
@Composable
fun GDetailCard(modifier: Modifier = Modifier, gap: Dp = 10.dp, content: @Composable ColumnScope.() -> Unit) {
    Column(modifier.fillMaxWidth().gGlassCard(RoundedCornerShape(GRadius.lg)).padding(14.dp), verticalArrangement = Arrangement.spacedBy(gap), content = content)
}

/** Its heading: an icon and a word in capitals, both quiet. */
@Composable
fun GDetailHeading(text: String, icon: String, modifier: Modifier = Modifier) {
    Row(modifier, horizontalArrangement = Arrangement.spacedBy(6.dp), verticalAlignment = Alignment.CenterVertically) {
        GIcon(icon, null, tint = G.colors.textSecondary, modifier = Modifier.size(14.dp))
        Text(text, style = G.type.caption2.copy(fontWeight = FontWeight.SemiBold, letterSpacing = 0.6.sp), color = G.colors.textSecondary)
    }
}

@Composable
fun GMetricCard(title: String, icon: String, value: String, detail: String, modifier: Modifier = Modifier) {
    Column(modifier.heightIn(min = 118.dp).gGlassCard(RoundedCornerShape(GRadius.lg)).padding(14.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
        GDetailHeading(title, icon)
        Text(value, style = G.type.title.copy(fontWeight = FontWeight.Medium, fontSize = 28.sp), color = G.colors.textPrimary, maxLines = 1)
        Spacer(Modifier.weight(1f, fill = false))
        if (detail.isNotEmpty()) Text(detail, style = G.type.caption, color = G.colors.textSecondary, maxLines = 2)
    }
}
