package com.masmarino.gabarit

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.Dp
import kotlin.math.cos
import kotlin.math.sin

/** When, in a `GSmokeBurst`'s progress, nothing is seen under it: the moment to change what it hides. */
const val GSmokePeak = 0.35f

/** A puff of smoke around something `size` across, `progress` from 0 to 1. `wide`: it goes farther. */
@Composable
fun GSmokeBurst(progress: Float, size: Dp, modifier: Modifier = Modifier, wide: Boolean = false) {
    if (progress <= 0f || progress >= 1f) return
    Canvas(modifier.size(size * (if (wide) 3f else 1.8f))) {
        val middle = Offset(this.size.width / 2, this.size.height / 2)
        val r = size.toPx() / 2
        val rise = (progress / GSmokePeak).coerceIn(0f, 1f)
        val fade = ((progress - GSmokePeak) / (1 - GSmokePeak)).coerceIn(0f, 1f)
        val cover = if (progress < GSmokePeak) rise else (1 - fade) * (1 - fade)
        drawCircle(Color(0xFFE4E9EE).copy(alpha = cover), r * (0.7f + (if (wide) 0.6f else 0.45f) * rise + (if (wide) 0.25f else 0.2f) * fade), middle)
        drawCircle(Color(0xFFF4F6F8).copy(alpha = cover), r * (0.45f + (if (wide) 0.5f else 0.4f) * rise), middle - Offset(r * 0.15f, r * 0.2f))
        for (k in 0 until 11) {
            val angle = k * (2 * Math.PI / 11) + k * 0.37
            val far = r * (if (wide) 1.25f - 0.45f * rise + 1.2f * fade else 1.0f - 0.35f * rise + 0.8f * fade) * (0.85f + (k % 3) * 0.12f)
            val p = middle + Offset((kotlin.math.cos(angle) * far).toFloat(), (kotlin.math.sin(angle) * far).toFloat())
            val grey = if (k % 2 == 0) Color(0xFFD3DAE2) else Color(0xFFA9B4C0)
            val radius = if (wide) 0.35f + 0.2f * rise + 0.25f * fade else 0.28f + 0.16f * rise + 0.2f * fade
            drawCircle(grey.copy(alpha = if (progress < GSmokePeak) 0.9f * rise else 0.9f * (1 - fade)), r * radius * (0.8f + (k % 4) * 0.12f), p)
        }
    }
}
