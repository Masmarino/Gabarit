package com.masmarino.gabarit

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.clipPath

private const val FLAT_FILL = 0.07f
private const val THIN_FLAT_FILL = 0.05f

internal object GNestedEdge {
    const val BOTTOM = 0.2f
    const val PASSAGE = 0.08f
    const val PASSAGE_Y = 2f
    const val PASSAGE_BLUR = 6f
    const val CONTACT_Y = 1f
    const val CONTACT_BLUR = 3f
}

@Composable
internal fun Modifier.gFlatLens(shape: Shape, thin: Boolean = false, tint: Color = Color.Transparent, light: () -> Float = { 0f }): Modifier =
    gFlatControl(shape, G.colors.ink.copy(alpha = if (thin) THIN_FLAT_FILL else FLAT_FILL), tint, light)

@Composable
internal fun Modifier.gRealLens(
    shape: Shape,
    white: Color = G.colors.glassLiquid,
    shadow: Boolean = true,
    tint: Color = Color.Transparent,
    light: () -> Float = { 0f },
    floats: Boolean = false,
): Modifier {
    val colors = G.colors
    val contrast = G.highContrast
    val shadows = buildList {
        if (shadow) add(gLiquidShadow(colors))
        if (floats && !contrast) addAll(gFloatingShadows(colors))
    }
    return drawWithCache {
        val path = shape.createOutline(size, layoutDirection, this).path()
        val drawShadow = shadowPainter(shape, path, shadows)
        onDrawWithContent {
            drawShadow()
            clipPath(path) {
                drawRect(white)
                drawTouch(Color.White, light(), tint)
            }
            if (!contrast && tint.isFaint) drawSheen(path, colors.liquidSheen)
            drawContent()
            when {
                contrast -> drawPath(path, colors.border, style = Stroke(gHairline.toPx()))
                floats -> {
                    drawEdgeLight(path, colors.liquidRimTop, Color.Transparent)
                    drawEdgeLight(path, Color.Transparent, colors.ink.copy(alpha = GNestedEdge.BOTTOM))
                }
                else -> drawEdgeLight(path, colors.liquidRimTop, colors.liquidRimBottom)
            }
        }
    }
}

private fun gFloatingShadows(colors: GColors) = listOf(
    GShadow(GNestedEdge.PASSAGE_Y, GNestedEdge.PASSAGE_BLUR, 0f, colors.ink.copy(alpha = GNestedEdge.PASSAGE)),
    GShadow(GNestedEdge.CONTACT_Y, GNestedEdge.CONTACT_BLUR, 0f, colors.glassShadowNear),
)
