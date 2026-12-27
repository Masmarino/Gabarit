package com.masmarino.gabarit

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.unit.dp

/** A sound's shape in `bars` bars, from `levels` (0 to 255); what was heard (`progress`, 0 to 1) in `played`. */
@Composable
fun GWaveform(levels: List<Int>, progress: Float, played: Color, rest: Color, bars: Int, modifier: Modifier) {
    Canvas(modifier) {
        val heights = if (levels.isEmpty()) List(bars) { 20 } else List(bars) { i ->
            val low = i * levels.size / bars
            val high = maxOf(low + 1, (i + 1) * levels.size / bars)
            levels.subList(minOf(low, levels.size - 1), minOf(high, levels.size)).maxOrNull() ?: 0
        }
        val step = size.width / heights.size
        heights.forEachIndexed { i, level ->
            val height = maxOf(3.dp.toPx(), size.height * level / 255f)
            drawRoundRect(if (i.toFloat() / heights.size < progress) played else rest, Offset(i * step + step * 0.2f, (size.height - height) / 2),
                Size(maxOf(1.5f, step * 0.6f), height), CornerRadius(step * 0.3f))
        }
    }
}

/** One bar for each of `levels` (0 to 1); what was heard (`progress`, 0 to 1) in `played`. */
@Composable
fun GWaveform(levels: List<Float>, progress: Float, played: Color, rest: Color, modifier: Modifier = Modifier) {
    Canvas(modifier.size((levels.size * 3 + (levels.size - 1).coerceAtLeast(0) * 2).dp, 26.dp).clearAndSetSemantics { }) {
        val width = 3.dp.toPx()
        val step = 5.dp.toPx()
        levels.forEachIndexed { i, level ->
            val height = (4f + level * 20f).dp.toPx()
            val heard = progress > 0f && (i + 0.5f) / levels.size <= progress
            drawRoundRect(if (heard) played else rest, Offset(i * step, (size.height - height) / 2), Size(width, height), CornerRadius(width / 2))
        }
    }
}
