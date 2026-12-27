package com.masmarino.gabarit

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/** A large dial: how much is left (`progress`, 0 to 1), swept in its colour, around what it counts. */
@Composable
fun GDial(progress: Float, color: Color, modifier: Modifier = Modifier, size: Dp = 240.dp, content: @Composable () -> Unit) {
    val track = G.colors.hairline
    Box(modifier.size(size), contentAlignment = Alignment.Center) {
        Canvas(Modifier.fillMaxSize()) {
            val margin = 6.dp.toPx()
            val corner = Offset(margin, margin)
            val inside = Size(this.size.width - 2 * margin, this.size.height - 2 * margin)
            drawArc(track, 0f, 360f, false, corner, inside, style = Stroke(8.dp.toPx()))
            drawArc(Brush.sweepGradient(listOf(color.copy(alpha = 0.35f), color, color.copy(alpha = 0.35f))), -90f, 360f * progress, false,
                corner, inside, style = Stroke(8.dp.toPx(), cap = StrokeCap.Round))
        }
        content()
    }
}
