package com.masmarino.gabarit

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/** A ring that fills clockwise around `content` (`progress`, 0 to 1; null: the track alone). */
@Composable
fun GProgressRing(progress: Float?, size: Dp, modifier: Modifier = Modifier, thickness: Dp = 4.dp, color: Color = G.colors.accent,
                  brush: Brush = SolidColor(color), track: Color = color.copy(alpha = 0.18f), content: @Composable BoxScope.() -> Unit = {}) {
    Box(modifier.size(size), contentAlignment = Alignment.Center) {
        Canvas(Modifier.fillMaxSize()) {
            val line = thickness.toPx()
            val side = this.size.minDimension - line
            drawCircle(track, side / 2, style = Stroke(line))
            if (progress != null) drawArc(brush, -90f, 360f * progress, false, Offset((this.size.width - side) / 2, (this.size.height - side) / 2),
                Size(side, side), style = Stroke(line, cap = StrokeCap.Round))
        }
        content()
    }
}

/** A ring to open once: dashed while something waits behind it, plain once opened; the icon in its middle. */
@Composable
internal fun GDashedRing(icon: String, color: Color, dashed: Boolean, size: Dp = 26.dp, iconSize: Dp = 14.dp) {
    Box(Modifier.size(size), contentAlignment = Alignment.Center) {
        Canvas(Modifier.fillMaxSize()) {
            drawCircle(color, style = Stroke(2.dp.toPx(),
                pathEffect = if (dashed) PathEffect.dashPathEffect(floatArrayOf(3.dp.toPx(), 2.5.dp.toPx())) else null))
        }
        GIcon(icon, null, tint = color, modifier = Modifier.size(iconSize))
    }
}
