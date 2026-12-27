package com.masmarino.gabarit

import android.graphics.Bitmap
import android.util.LruCache
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Stable
import androidx.compose.runtime.remember
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ColorFilter
import androidx.compose.ui.graphics.FilterQuality
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.translate
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.unit.toSize
import kotlin.math.abs
import kotlin.math.ceil
import kotlin.math.cos
import kotlin.math.max
import kotlin.math.roundToInt
import kotlin.math.sin

@Stable
internal class GGroundPainter(
    private val spec: GGroundSpec,
    private val veil: Color,
    private val scene: GGroundScene?,
    private val window: Size,
) {
    /** `blurred` draws the photo's blurred copy, once it is there. */
    fun paint(scope: DrawScope, position: Offset, blurred: Boolean, filter: ColorFilter? = null) {
        val page = scene?.size?.takeIf { it.width > 0f } ?: window
        val photo = scene?.image
        val copy = scene?.blurred.takeIf { blurred && photo != null }
        val photoVeil = scene?.tone?.let { spec.glass.copy(alpha = it.veil) } ?: veil
        scope.drawGround(spec, copy ?: photo, proportions = photo, photoVeil, page, position - (scene?.origin ?: Offset.Zero), filter)
    }
}

@Composable
internal fun rememberGGroundPainter(): GGroundPainter {
    val spec = G.ground
    val veil = G.colors.groundVeil
    val scene = LocalGGroundScene.current
    val container = LocalWindowInfo.current.containerSize
    val view = LocalView.current.rootView
    val window = if (container.width > 0) container.toSize() else Size(view.width.toFloat(), view.height.toFloat())
    return remember(spec, veil, scene, window) { GGroundPainter(spec, veil, scene, window) }
}

internal fun DrawScope.drawGround(
    spec: GGroundSpec,
    image: ImageBitmap?,
    proportions: ImageBitmap? = image,
    veil: Color,
    page: Size,
    offset: Offset = Offset.Zero,
    filter: ColorFilter? = null,
) {
    if (page.width <= 0f || page.height <= 0f) return
    translate(-offset.x, -offset.y) {
        if (image != null) drawPhoto(image, proportions ?: image, page, filter)
        else {
            drawColours(spec, page, filter)
            drawLight(spec.light, page, filter)
        }
        if (veil.alpha > 0f) drawRect(veil, size = page)
    }
}

private fun DrawScope.drawPhoto(image: ImageBitmap, proportions: ImageBitmap, page: Size, filter: ColorFilter?) {
    val width = proportions.width.toFloat()
    val height = proportions.height.toFloat()
    val scale = max(page.width / width, page.height / height)
    val toImageX = image.width / width
    val toImageY = image.height / height
    val shownWidth = (page.width / scale).coerceIn(1f, width)
    val shownHeight = (page.height / scale).coerceIn(1f, height)
    drawImage(
        image,
        srcOffset = IntOffset(((width - shownWidth) / 2 * toImageX).roundToInt(), ((height - shownHeight) / 2 * toImageY).roundToInt()),
        srcSize = IntSize((shownWidth * toImageX).roundToInt().coerceIn(1, image.width), (shownHeight * toImageY).roundToInt().coerceIn(1, image.height)),
        dstSize = IntSize(page.width.roundToInt(), page.height.roundToInt()),
        filterQuality = FilterQuality.Low,
        colorFilter = filter,
    )
}

private fun DrawScope.drawColours(spec: GGroundSpec, page: Size, filter: ColorFilter?) {
    val corners = spec.corners
    if (corners == null) drawRect(gGroundGradient(spec, page), size = page, colorFilter = filter)
    else drawImage(GCornerPictures.of(corners), dstSize = IntSize(ceil(page.width).toInt(), ceil(page.height).toInt()),
        filterQuality = FilterQuality.Low, colorFilter = filter)
}

private fun DrawScope.drawLight(light: GGroundLight, page: Size, filter: ColorFilter?) {
    if (light.strength <= 0f) return
    val radius = (light.radius * max(page.width, page.height)).coerceAtLeast(1f)
    val wash = listOf(light.color.copy(alpha = light.strength), light.color.copy(alpha = 0f))
    drawRect(Brush.radialGradient(wash, Offset(light.x * page.width, light.y * page.height), radius), size = page, colorFilter = filter)
}

private object GCornerPictures {
    private const val SIDE = 64
    private val kept = LruCache<List<Color>, ImageBitmap>(8)

    fun of(corners: List<Color>): ImageBitmap = kept.get(corners) ?: draw(corners).also { kept.put(corners, it) }

    private fun draw(corners: List<Color>): ImageBitmap {
        fun mix(a: Float, b: Float, t: Float) = a + (b - a) * t
        val pixels = IntArray(SIDE * SIDE) { i ->
            val x = (i % SIDE) / (SIDE - 1f)
            val y = (i / SIDE) / (SIDE - 1f)
            fun at(channel: (Color) -> Float) =
                mix(mix(channel(corners[0]), channel(corners[1]), x), mix(channel(corners[2]), channel(corners[3]), x), y)
            Color(at { it.red }, at { it.green }, at { it.blue }).toArgb()
        }
        return Bitmap.createBitmap(pixels, SIDE, SIDE, Bitmap.Config.ARGB_8888).asImageBitmap()
    }
}

private fun gGroundGradient(spec: GGroundSpec, page: Size): Brush {
    val stops = if (spec.stops.size == 1) spec.stops + spec.stops else spec.stops
    val radians = Math.toRadians(spec.angle.toDouble())
    val direction = Offset(sin(radians).toFloat(), -cos(radians).toFloat())
    val half = (abs(page.width * direction.x) + abs(page.height * direction.y)) / 2
    val centre = Offset(page.width / 2, page.height / 2)
    return Brush.linearGradient(*Array(stops.size) { it.toFloat() / (stops.size - 1) to stops[it] },
        start = centre - direction * half, end = centre + direction * half)
}
