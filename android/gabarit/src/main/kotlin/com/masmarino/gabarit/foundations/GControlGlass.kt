package com.masmarino.gabarit

import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.snap
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Stable
import androidx.compose.runtime.State
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.drawscope.clipPath
import androidx.compose.ui.graphics.graphicsLayer

/** How buttons and controls look: plain surfaces, or capsules of real glass. */
enum class GButtonLook { Glass, Capsule }

val LocalGButtonLook = compositionLocalOf { GButtonLook.Glass }

@Composable
internal fun gRealGlass(): Boolean = LocalGButtonLook.current == GButtonLook.Capsule

internal enum class GControlPlace { Ground, Glass, Liquid }

@Composable
internal fun gControlPlace(): GControlPlace = when {
    LocalGOnLiquid.current -> GControlPlace.Liquid
    LocalGOnGlass.current || LocalGFormCard.current || LocalGInSheet.current -> GControlPlace.Glass
    else -> GControlPlace.Ground
}

@Stable
internal class GPressGlow(scale: State<Float>, light: State<Float>) {
    val scale: Float by scale
    val light: Float by light
}

@Composable
internal fun rememberGPressGlow(pressed: Boolean, grow: Boolean = true): GPressGlow {
    val still = gReduceMotion()
    val scale = animateFloatAsState(if (pressed && grow && !still) GGlassValues.controlPressScale else 1f,
        if (still) snap() else GMotion.bouncy(), label = "press")
    val light = animateFloatAsState(if (pressed) GGlassValues.controlPressLight else 0f,
        if (still) snap() else if (pressed) GMotion.linear() else GMotion.quick(), label = "light")
    return remember(scale, light) { GPressGlow(scale, light) }
}

private const val THIN_WHITE = 0.6f

@Composable
internal fun Modifier.gControlGlass(
    shape: Shape,
    pressed: Boolean,
    tint: Color = Color.Transparent,
    thin: Boolean = false,
    grow: Boolean = true,
    floats: Boolean = true,
): Modifier {
    val glow = rememberGPressGlow(pressed, grow)
    val light = { glow.light }
    val grown = graphicsLayer { scaleX = glow.scale; scaleY = glow.scale }
    val real = gRealGlass()
    return when (gControlPlace()) {
        GControlPlace.Liquid -> grown.gPlainControl(shape, tint, light)
        GControlPlace.Glass ->
            if (real) grown.gRealLens(shape, gLensWhite(thin), shadow = !thin, tint, light,
                floats = floats && tint.alpha == 0f && G.ground.kind == GGlassKind.LIGHT)
            else grown.gFlatLens(shape, thin, tint, light)
        GControlPlace.Ground ->
            if (real) grown.gRealLiquidGlass(shape, shadow = !thin, white = if (thin) THIN_WHITE else 1f, tint = tint, light = light)
            else grown.gFlatLiquidGlass(shape, thin, tint, light)
    }
}

@Composable
private fun gLensWhite(thin: Boolean): Color {
    val white = if (G.reduceTransparency) G.ground.glass.copy(alpha = GGlassValues.reduced) else G.colors.glassLiquid
    return if (thin) white.copy(alpha = white.alpha * THIN_WHITE) else white
}

@Composable
private fun Modifier.gPlainControl(shape: Shape, tint: Color, light: () -> Float): Modifier {
    val press = G.colors.press
    return drawWithCache {
        val path = shape.createOutline(size, layoutDirection, this).path()
        onDrawBehind {
            clipPath(path) {
                if (tint.alpha > 0f) drawRect(tint)
                if (light() > 0f) drawRect(press.copy(alpha = press.alpha * light() / GGlassValues.controlPressLight))
            }
        }
    }
}
