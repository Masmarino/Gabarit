package com.masmarino.gabarit

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Outline
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.addOutline
import androidx.compose.ui.graphics.compositeOver
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.clipPath
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.unit.dp

private const val THIN_FILL = 0.04f
private const val REGULAR_FILL = 0.07f
private const val TINTED_STEP = 0.02f
internal val gHairline = 1.dp

@Composable
internal fun gFlatFill(density: GGlassDensity): Color = when {
    G.ground.kind == GGlassKind.TINTED -> gFlatBase()
    density == GGlassDensity.Thin -> G.colors.ink.copy(alpha = THIN_FILL)
    density == GGlassDensity.Regular -> G.colors.ink.copy(alpha = REGULAR_FILL)
    else -> gFlatOpaque()
}

@Composable
internal fun gFlatOpaque(): Color =
    if (G.ground.kind == GGlassKind.TINTED) gFlatBase() else lerp(gFlatBase(), G.colors.ink.copy(alpha = 1f), REGULAR_FILL)

@Composable
private fun gFlatBase(): Color {
    if (G.ground.kind != GGlassKind.TINTED) return G.ground.glass.copy(alpha = 1f)
    val seen = G.colors.groundVeil.compositeOver(G.ground.middle).copy(alpha = 1f)
    return lerp(seen, G.colors.ink.copy(alpha = 1f), TINTED_STEP)
}

@Composable
internal fun gFlatLine(): Color = if (G.highContrast) G.colors.border else G.colors.ink.copy(alpha = GGlassValues.flatLine)

@Composable
internal fun Modifier.gFlatSurface(shape: Shape, fill: Color): Modifier {
    val line = gFlatLine()
    return drawWithCache {
        val path = shape.createOutline(size, layoutDirection, this).path()
        onDrawBehind {
            drawPath(path, fill)
            drawPath(path, line, style = Stroke(gHairline.toPx()))
        }
    }
}

@Composable
internal fun Modifier.gFlatControl(shape: Shape, fill: Color, tint: Color, light: () -> Float): Modifier {
    val ink = G.colors.ink
    val line = gFlatLine()
    return drawWithCache {
        val path = shape.createOutline(size, layoutDirection, this).path()
        onDrawWithContent {
            clipPath(path) {
                drawRect(fill)
                drawTouch(ink, light(), tint)
            }
            drawContent()
            if (tint.isFaint) drawPath(path, line, style = Stroke(gHairline.toPx()))
        }
    }
}

internal fun DrawScope.drawTouch(color: Color, light: Float, tint: Color) {
    if (light > 0f) drawRect(color.copy(alpha = light))
    if (tint.alpha > 0f) drawRect(tint)
}

internal val Color.isFaint: Boolean get() = alpha < 0.5f

internal fun Outline.path(): Path = Path().apply { addOutline(this@path) }
