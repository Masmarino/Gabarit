package com.masmarino.gabarit

import android.graphics.Bitmap
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Canvas as ComposeCanvas
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.PathOperation
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.asAndroidBitmap
import androidx.compose.ui.graphics.drawscope.CanvasDrawScope
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.scale
import androidx.compose.ui.graphics.drawscope.translate
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import kotlin.math.PI
import kotlin.math.cos
import kotlin.math.sin

private val Sun = Color(0xFFF5A623)
private val Moon = Color(0xFF8F9BE0)
private val Water = Color(0xFF4A9EEC)

/**
 * The weather in colours, by the name of its symbol on Apple platforms (`cloud.sun.fill`, `sunset.fill`…). `cloud`: the
 * colour of the clouds, seen on a light ground as on a dark one by default.
 */
@Composable
fun GWeatherSymbol(name: String, contentDescription: String?, modifier: Modifier = Modifier, size: Dp = 24.dp, cloud: Color = cloudColor(G.isDark)) {
    Canvas((if (contentDescription == null) modifier else modifier.semantics { this.contentDescription = contentDescription }).size(size)) {
        weatherSymbol(name, this.size.minDimension, cloud)
    }
}

/** Everything is drawn in a square of 24. */
private fun DrawScope.weatherSymbol(name: String, size: Float, cloud: Color) {
    scale(size / 24, size / 24, Offset.Zero) {
        when {
            name.startsWith("sunrise") || name.startsWith("sunset") -> horizon()
            name.startsWith("sun.") -> sun(Offset(12f, 12f), 5f)
            name.startsWith("moon") -> moon(Offset(12f, 12f), 8f)
            name.startsWith("cloud.sun") -> { sun(Offset(16f, 8f), 3.8f); cloud(cloud, 3f) }
            name.startsWith("cloud.moon") -> { moon(Offset(16.5f, 7.5f), 5.5f); cloud(cloud, 3f) }
            name.startsWith("cloud.fog") -> { cloud(cloud, -2.5f); for (y in listOf(18.5f, 21.5f)) drawLine(cloud.copy(alpha = 0.8f), Offset(5f, y), Offset(19f, y), 1.6f, StrokeCap.Round) }
            name.startsWith("cloud.snow") -> { cloud(cloud, -2.5f); for ((x, y) in listOf(8f to 19f, 12f to 21.5f, 16f to 19f)) drawCircle(Water, 1.2f, Offset(x, y)) }
            name.startsWith("cloud.bolt") -> { cloud(cloud, -2.5f); bolt(); drop(7.5f); drop(18f) }
            name.startsWith("cloud.rain") || name.startsWith("cloud.drizzle") -> { cloud(cloud, -2.5f); drop(8f); drop(12.5f); drop(17f) }
            else -> cloud(cloud, 0f)
        }
    }
}

private fun DrawScope.sun(center: Offset, radius: Float) {
    drawCircle(Sun, radius, center)
    for (ray in 0 until 8) {
        val angle = ray * PI.toFloat() / 4
        val way = Offset(cos(angle), sin(angle))
        drawLine(Sun, center + way * (radius * 1.45f), center + way * (radius * 1.85f), radius * 0.32f, StrokeCap.Round)
    }
}

private fun DrawScope.moon(center: Offset, radius: Float) {
    val disc = Path().apply { addOval(Rect(center, radius)) }
    val bite = Path().apply { addOval(Rect(center + Offset(radius * 0.5f, -radius * 0.45f), radius * 0.85f)) }
    drawPath(Path.combine(PathOperation.Difference, disc, bite), Moon)
}

private fun DrawScope.cloud(color: Color, down: Float) = translate(top = down) {
    val shape = listOf(Rect(Offset(7f, 13.5f), 4.5f), Rect(Offset(12f, 10.5f), 5.8f), Rect(Offset(17.3f, 13.7f), 4.3f))
        .fold(Path().apply { addRect(Rect(Offset(7f, 12f), Size(10.3f, 6f))) }) { path, oval ->
            Path.combine(PathOperation.Union, path, Path().apply { addOval(oval) })
        }
    drawPath(shape, color)
}

private fun DrawScope.drop(x: Float) = drawLine(Water, Offset(x, 18f), Offset(x - 1.4f, 21.8f), 1.7f, StrokeCap.Round)

private fun DrawScope.bolt() = drawPath(Path().apply {
    moveTo(13.6f, 13f); lineTo(9.6f, 18.8f); lineTo(12.2f, 18.8f); lineTo(11f, 23f); lineTo(15.4f, 17f); lineTo(12.8f, 17f); close()
}, Sun)

private fun DrawScope.horizon() {
    drawArc(Sun, 180f, 180f, true, Offset(7f, 11f), Size(10f, 10f))
    for (ray in 0..4) {
        val angle = PI.toFloat() * (1 + ray / 4f)
        val way = Offset(cos(angle), sin(angle))
        drawLine(Sun, Offset(12f, 16f) + way * 7.2f, Offset(12f, 16f) + way * 9.2f, 1.6f, StrokeCap.Round)
    }
    drawLine(Sun, Offset(3f, 19f), Offset(21f, 19f), 1.6f, StrokeCap.Round)
}

/** The same drawing as an image of `size` pixels, for what Compose does not draw (a home screen widget). */
fun gWeatherSymbolBitmap(name: String, size: Int, dark: Boolean): Bitmap {
    val image = ImageBitmap(size, size)
    CanvasDrawScope().draw(Density(1f), LayoutDirection.Ltr, ComposeCanvas(image), Size(size.toFloat(), size.toFloat())) {
        weatherSymbol(name, size.toFloat(), cloudColor(dark))
    }
    return image.asAndroidBitmap()
}

private fun cloudColor(dark: Boolean) = if (dark) Color(0xFFA3AFC0) else Color(0xFF8B97A8)
