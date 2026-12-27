package com.masmarino.gabarit

import android.graphics.BlurMaskFilter
import android.graphics.Paint
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.CacheDrawScope
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.ClipOp
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.asAndroidPath
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.clipPath
import androidx.compose.ui.graphics.drawscope.drawIntoCanvas
import androidx.compose.ui.graphics.drawscope.translate
import androidx.compose.ui.graphics.nativeCanvas
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.unit.dp

internal class GShadow(val y: Float, val blur: Float, val spread: Float, val color: Color)

/** Paints `shadows` around `shape` only: the glass is translucent, a shadow under it would show through. */
internal fun CacheDrawScope.shadowPainter(shape: Shape, path: Path, shadows: List<GShadow>): DrawScope.() -> Unit {
    if (shadows.all { it.color.alpha == 0f }) return {}
    val prepared = shadows.map { shadow ->
        val spread = shadow.spread.dp.toPx()
        val grown = Size((size.width + 2 * spread).coerceAtLeast(1f), (size.height + 2 * spread).coerceAtLeast(1f))
        val outline = shape.createOutline(grown, layoutDirection, this).path()
        outline.translate(Offset(-spread, -spread + shadow.y.dp.toPx()))
        outline.asAndroidPath() to blurPaint(shadow.color, shadow.blur.dp.toPx())
    }
    return {
        clipPath(path, ClipOp.Difference) {
            drawIntoCanvas { canvas -> prepared.forEach { (outline, paint) -> canvas.nativeCanvas.drawPath(outline, paint) } }
        }
    }
}

/** CSS's blur is twice the Gaussian's sigma; Skia's radius is about sigma / 0.57735. */
private fun blurPaint(color: Color, cssBlur: Float) = Paint(Paint.ANTI_ALIAS_FLAG).apply {
    this.color = color.toArgb()
    maskFilter = BlurMaskFilter((cssBlur / 2 / 0.57735f).coerceAtLeast(0.5f), BlurMaskFilter.Blur.NORMAL)
}

internal fun DrawScope.drawEdgeLight(path: Path, top: Color, bottom: Color) {
    val rim = Brush.verticalGradient(0f to top, 0.5f to Color.Transparent, 1f to bottom)
    clipPath(path) { drawPath(path, rim, style = Stroke(2.dp.toPx())) }
}

internal fun DrawScope.drawSheen(path: Path, sheen: Color) {
    clipPath(path) {
        drawRect(Brush.verticalGradient(listOf(sheen, Color.Transparent), startY = 0f, endY = 8.dp.toPx()))
        drawRect(Brush.verticalGradient(listOf(Color.Transparent, sheen), startY = size.height - 6.dp.toPx(), endY = size.height))
    }
}

@Composable
internal fun Modifier.gGlassLight(shape: Shape): Modifier {
    val top = if (G.isDark) 0.35f else 0.70f
    val bottom = if (G.isDark) 0.22f else 0.45f
    return drawWithCache {
        val path = shape.createOutline(size, layoutDirection, this).path()
        fun light(share: Float, from: Float, to: Float) = Brush.verticalGradient(
            0f to Color.White.copy(alpha = top * share), from to Color.White.copy(alpha = 0f),
            to to Color.White.copy(alpha = 0f), 1f to Color.White.copy(alpha = bottom * share))
        val edge = light(1f, 0.42f, 0.58f)
        val glints = light(0.28f, 0.22f, 0.78f)
        onDrawWithContent {
            drawContent()
            clipPath(path) { drawRect(glints) }
            drawPath(path, edge, style = Stroke(gHairline.toPx()))
        }
    }
}
