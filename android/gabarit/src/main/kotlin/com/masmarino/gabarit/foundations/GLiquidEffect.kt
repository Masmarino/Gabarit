package com.masmarino.gabarit

import android.graphics.ColorMatrixColorFilter
import android.graphics.RenderEffect as AndroidRenderEffect
import android.graphics.RuntimeShader
import android.graphics.Shader
import android.os.Build
import androidx.annotation.RequiresApi
import androidx.compose.ui.draw.CacheDrawScope
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.ColorMatrix
import androidx.compose.ui.graphics.RenderEffect
import androidx.compose.ui.graphics.asComposeRenderEffect
import androidx.compose.ui.unit.dp

internal fun gLiquidMatrix(saturation: Float): ColorMatrix = ColorMatrix().apply {
    setToSaturation(saturation)
    val b = GGlassValues.brightnessLiquid
    timesAssign(ColorMatrix(floatArrayOf(b, 0f, 0f, 0f, 0f, 0f, b, 0f, 0f, 0f, 0f, 0f, b, 0f, 0f, 0f, 0f, 0f, 1f, 0f)))
}

internal fun CacheDrawScope.gLiquidEffect(size: Size, corner: Float, density: Float, saturation: Float): RenderEffect {
    val radius = GGlassValues.blurLiquid.dp.toPx()
    val blurred = AndroidRenderEffect.createBlurEffect(radius, radius, Shader.TileMode.CLAMP)
    val coloured = AndroidRenderEffect.createColorFilterEffect(ColorMatrixColorFilter(gLiquidMatrix(saturation).values), blurred)
    if (Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU || size.isEmpty()) return coloured.asComposeRenderEffect()
    return AndroidRenderEffect.createChainEffect(GRefraction.effect(size, corner, density), coloured).asComposeRenderEffect()
}

/** Near its contour, a glass draws what is under it from a little further in, as through a lens's rounded edge. */
@RequiresApi(Build.VERSION_CODES.TIRAMISU)
private object GRefraction {
    private const val EDGE = 10f
    private const val STRENGTH = 6f
    private const val SOURCE = """
        uniform shader content;
        uniform float2 size;
        uniform float radius;
        uniform float edge;
        uniform float strength;

        float box(float2 p, float2 b, float r) {
            float2 q = abs(p) - b + r;
            return min(max(q.x, q.y), 0.0) + length(max(q, 0.0)) - r;
        }

        half4 main(float2 coord) {
            float2 half_size = size * 0.5;
            float2 p = coord - half_size;
            float d = box(p, half_size, radius);
            float t = clamp(1.0 + d / edge, 0.0, 1.0);
            if (t <= 0.0) return content.eval(coord);
            float2 n = float2(box(p + float2(1.0, 0.0), half_size, radius) - box(p - float2(1.0, 0.0), half_size, radius),
                              box(p + float2(0.0, 1.0), half_size, radius) - box(p - float2(0.0, 1.0), half_size, radius));
            float len = length(n);
            if (len > 0.0) n = n / len;
            return content.eval(coord - n * strength * t * t);
        }
    """

    fun effect(size: Size, corner: Float, density: Float): AndroidRenderEffect {
        val half = size.minDimension / 2
        val shader = RuntimeShader(SOURCE).apply {
            setFloatUniform("size", size.width, size.height)
            setFloatUniform("radius", corner.coerceAtMost(half))
            setFloatUniform("edge", (EDGE * density).coerceAtMost(half).coerceAtLeast(1f))
            setFloatUniform("strength", STRENGTH * density)
        }
        return AndroidRenderEffect.createRuntimeShaderEffect(shader, "content")
    }
}
