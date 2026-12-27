package com.masmarino.gabarit

import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.ColorMatrix
import android.graphics.ColorMatrixColorFilter
import android.graphics.Paint
import android.graphics.Rect
import android.util.Log
import android.util.LruCache
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.asAndroidBitmap
import androidx.compose.ui.graphics.asImageBitmap
import java.lang.ref.WeakReference
import kotlin.coroutines.cancellation.CancellationException
import kotlin.math.roundToInt
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.currentCoroutineContext
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.withContext

private const val IMMEDIATE_PIXELS = 1_000_000L

/** A photo's blurred copy: at once for a small photo, off the UI thread for a larger one (null meanwhile). */
@Composable
internal fun rememberGGroundBlur(image: ImageBitmap?): ImageBitmap? {
    var blurred by remember(image) { mutableStateOf(image?.let(::blurAtOnce)) }
    LaunchedEffect(image) {
        if (image != null && blurred == null) blurred = withContext(Dispatchers.Default) { GGroundBlur.compute(image) }
    }
    return blurred
}

private fun blurAtOnce(image: ImageBitmap): ImageBitmap? =
    GGroundBlur.cached(image) ?: if (image.width.toLong() * image.height <= IMMEDIATE_PIXELS) GGroundBlur.computeNow(image) else null

internal object GGroundBlur {
    const val WIDTH = 72
    private const val RADIUS = 4
    private const val PASSES = 3

    private class Entry(val source: WeakReference<ImageBitmap>, val blurred: ImageBitmap)
    private val cache = LruCache<String, Entry>(16)

    private fun key(source: ImageBitmap) = "${System.identityHashCode(source)}:${source.width}x${source.height}"

    fun cached(source: ImageBitmap): ImageBitmap? = cache.get(key(source))?.takeIf { it.source.get() === source }?.blurred

    /** Stops between two steps once its coroutine is cancelled. */
    suspend fun compute(source: ImageBitmap): ImageBitmap? {
        val context = currentCoroutineContext()
        return blurOrNull(source) { context.ensureActive() }
    }

    fun computeNow(source: ImageBitmap): ImageBitmap? = blurOrNull(source) {}

    private fun blurOrNull(source: ImageBitmap, check: () -> Unit): ImageBitmap? =
        try {
            cached(source) ?: blur(source, check)?.also { cache.put(key(source), Entry(WeakReference(source), it)) }
        } catch (e: CancellationException) {
            throw e
        } catch (e: Throwable) {
            Log.w("Gabarit", "The ground's blur: $e")
            null
        }

    private fun blur(source: ImageBitmap, check: () -> Unit): ImageBitmap? {
        val raw = source.asAndroidBitmap()
        val readable = raw.readable() ?: return null
        val width = WIDTH.coerceAtMost(readable.width).coerceAtLeast(1)
        val height = (readable.height.toFloat() * width / readable.width).roundToInt().coerceAtLeast(1)
        var halved = readable
        try {
            // Halved step by step: a single step from 1,600 to 72 points would skip pixels.
            while (halved.width / 2 >= width * 2) {
                check()
                val half = Bitmap.createScaledBitmap(halved, halved.width / 2, (halved.height / 2).coerceAtLeast(1), true)
                if (halved !== raw) halved.recycle()
                halved = half
            }
            return halved.saturated(width, height).also { small ->
                val pixels = IntArray(width * height)
                small.getPixels(pixels, 0, width, 0, 0, width, height)
                repeat(PASSES) { check(); boxBlur(pixels, width, height, RADIUS) }
                small.setPixels(pixels, 0, width, 0, 0, width, height)
            }.asImageBitmap()
        } finally {
            if (halved !== raw) halved.recycle()
            if (readable !== raw && readable !== halved) readable.recycle()
        }
    }

    private fun Bitmap.saturated(width: Int, height: Int): Bitmap {
        val small = Bitmap.createBitmap(width, height, Bitmap.Config.ARGB_8888)
        val paint = Paint(Paint.FILTER_BITMAP_FLAG).apply {
            colorFilter = ColorMatrixColorFilter(ColorMatrix().apply { setSaturation(GGlassValues.saturationContent) })
        }
        Canvas(small).drawBitmap(this, Rect(0, 0, this.width, this.height), Rect(0, 0, width, height), paint)
        return small
    }

    private fun boxBlur(pixels: IntArray, width: Int, height: Int, radius: Int) {
        val between = IntArray(pixels.size)
        blurLines(pixels, between, width, height, radius, horizontal = true)
        blurLines(between, pixels, width, height, radius, horizontal = false)
    }

    private fun blurLines(source: IntArray, out: IntArray, width: Int, height: Int, radius: Int, horizontal: Boolean) {
        val lines = if (horizontal) height else width
        val length = if (horizontal) width else height
        val divisor = 2 * radius + 1
        for (line in 0 until lines) {
            fun index(i: Int): Int {
                val at = i.coerceIn(0, length - 1)
                return if (horizontal) line * width + at else at * width + line
            }
            var alpha = 0
            var red = 0
            var green = 0
            var blue = 0
            fun add(pixel: Int, sign: Int) {
                alpha += sign * (pixel ushr 24)
                red += sign * (pixel shr 16 and 0xFF)
                green += sign * (pixel shr 8 and 0xFF)
                blue += sign * (pixel and 0xFF)
            }
            for (i in -radius..radius) add(source[index(i)], 1)
            for (i in 0 until length) {
                out[index(i)] = (alpha / divisor shl 24) or (red / divisor shl 16) or (green / divisor shl 8) or (blue / divisor)
                add(source[index(i + radius + 1)], 1)
                add(source[index(i - radius)], -1)
            }
        }
    }
}

/** A GPU bitmap cannot be read point by point: a copy stands for it. */
private fun Bitmap.readable(): Bitmap? = if (config == Bitmap.Config.HARDWARE) copy(Bitmap.Config.ARGB_8888, false) else this

internal fun gPhotoTone(spec: GGroundSpec, small: ImageBitmap): GGroundTone {
    val bitmap = small.asAndroidBitmap().let { it.readable() ?: it }
    val pixels = IntArray(bitmap.width * bitmap.height)
    bitmap.getPixels(pixels, 0, bitmap.width, 0, 0, bitmap.width, bitmap.height)
    val colors = pixels.map { Color(it).copy(alpha = 1f) }
    val darkest = colors.minBy { GLuminance.of(it) }
    val brightest = colors.maxBy { GLuminance.of(it) }
    return gToneOf(spec.copy(name = "photo", angle = 180f, stops = listOf(darkest, brightest),
        light = GGroundLight(darkest, 0.5f, 0.5f, 1f, 0f), ink = spec.resolvedInk, shade = spec.resolvedShade))
}
