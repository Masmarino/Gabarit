package com.masmarino.gabarit

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.LocalContentColor
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.remember
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ColorFilter
import androidx.compose.ui.graphics.Outline
import androidx.compose.ui.graphics.RenderEffect
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.clipPath
import androidx.compose.ui.graphics.drawscope.translate
import androidx.compose.ui.graphics.layer.GraphicsLayer
import androidx.compose.ui.graphics.layer.drawLayer
import androidx.compose.ui.graphics.nativeCanvas
import androidx.compose.ui.graphics.rememberGraphicsLayer
import androidx.compose.ui.unit.dp

internal val LocalGOnLiquid = staticCompositionLocalOf { false }

private const val AMBIENCE_SATURATION = 1.1f
private const val LIGHT_AMBIENCE_FROST = 0.4f
private const val THIN_FLAT_FILL = 0.06f

/** The ground of what commands and floats: a plain surface or, with `keepGlass`, real glass over the ground and `backdrop`. */
@Composable
fun Modifier.gLiquidGlass(
    shape: Shape = RoundedCornerShape(GRadius.pill),
    backdrop: GBackdrop? = null,
    shadow: Boolean = true,
    keepGlass: Boolean = false,
): Modifier = if (keepGlass) gRealLiquidGlass(shape, backdrop, shadow) else gFlatLiquidGlass(shape)

@Composable
internal fun Modifier.gFlatLiquidGlass(
    shape: Shape,
    thin: Boolean = false,
    tint: Color = Color.Transparent,
    light: () -> Float = { 0f },
): Modifier = gFlatControl(shape, if (thin) G.colors.ink.copy(alpha = THIN_FLAT_FILL) else gFlatOpaque(), tint, light)

@Composable
internal fun Modifier.gRealLiquidGlass(
    shape: Shape,
    backdrop: GBackdrop? = null,
    shadow: Boolean = true,
    white: Float = 1f,
    tint: Color = Color.Transparent,
    light: () -> Float = { 0f },
): Modifier {
    val colors = G.colors
    val reduced = G.reduceTransparency
    val contrast = G.highContrast
    val dense = G.ground.glass.copy(alpha = GGlassValues.reduced)
    val painter = rememberGGroundPainter()
    val position = remember { GPosition() }
    val layer = rememberGraphicsLayer()
    val scene = LocalGGroundScene.current
    val saturation = if (G.ground.isAmbience) AMBIENCE_SATURATION else GGlassValues.saturationLiquid
    val frost = if (G.ground.isAmbience && G.ground.mode == GGroundMode.LIGHT) LIGHT_AMBIENCE_FROST else 0f
    val filter = remember(saturation) { ColorFilter.colorMatrix(gLiquidMatrix(saturation)) }
    val shadows = if (shadow) listOf(gLiquidShadow(colors)) else emptyList()
    return followsPosition(position).drawWithCache {
        val outline = shape.createOutline(size, layoutDirection, this)
        val path = outline.path()
        val drawShadow = shadowPainter(shape, path, shadows)
        val effect = gLiquidEffect(size, outline.cornerRadius(size), density = 1.dp.toPx(), saturation)
        onDrawWithContent {
            drawShadow()
            clipPath(path) {
                if (reduced) drawRect(dense)
                else {
                    if (drawContext.canvas.nativeCanvas.isHardwareAccelerated) drawLiveBlur(layer, effect, painter, position.value, backdrop)
                    else painter.paint(this, position.value, blurred = true, filter = filter)
                    drawRect(gLiquidWhite(scene?.tone?.let { Color.White.copy(alpha = it.liquid) } ?: colors.glassLiquid, frost, white))
                }
                drawTouch(Color.White, light(), tint)
            }
            if (!contrast && tint.isFaint) drawSheen(path, colors.liquidSheen)
            drawContent()
            if (contrast) drawPath(path, colors.border, style = Stroke(gHairline.toPx()))
            else drawEdgeLight(path, colors.liquidRimTop, colors.liquidRimBottom)
        }
    }
}

private fun DrawScope.drawLiveBlur(layer: GraphicsLayer, effect: RenderEffect, painter: GGroundPainter, position: Offset, backdrop: GBackdrop?) {
    layer.renderEffect = effect
    layer.record {
        painter.paint(this, position, blurred = false)
        if (backdrop != null && backdrop.recorded) {
            val shift = backdrop.position.value - position
            translate(shift.x, shift.y) { drawLayer(backdrop.layer) }
        }
    }
    drawLayer(layer)
}

private fun gLiquidWhite(base: Color, frost: Float, share: Float): Color = base.copy(alpha = (base.alpha + (1f - base.alpha) * frost) * share)

private fun Outline.cornerRadius(size: Size): Float = when (this) {
    is Outline.Rounded -> roundRect.topLeftCornerRadius.x
    is Outline.Rectangle -> 0f
    is Outline.Generic -> size.minDimension / 2
}

internal fun gLiquidShadow(colors: GColors) =
    GShadow(GGlassValues.shadowLiquidY, GGlassValues.shadowLiquidBlur, GGlassValues.shadowLiquidSpread, colors.liquidShadow)

/** A liquid glass holding a box; what floats inside it stays plain. */
@Composable
fun GLiquidGlass(
    modifier: Modifier = Modifier,
    shape: Shape = RoundedCornerShape(GRadius.pill),
    backdrop: GBackdrop? = null,
    contentAlignment: Alignment = Alignment.CenterStart,
    keepGlass: Boolean = false,
    content: @Composable BoxScope.() -> Unit,
) {
    Box(modifier.gLiquidGlass(shape, backdrop, keepGlass = keepGlass), contentAlignment = contentAlignment) {
        CompositionLocalProvider(LocalContentColor provides G.colors.ink, LocalGOnLiquid provides true) { content() }
    }
}
