package com.masmarino.gabarit

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.compositeOver
import androidx.compose.ui.graphics.drawscope.clipPath
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp

/** What is below already lies on glass: `gGlassCard` draws none of its own. */
val LocalGInGlass = compositionLocalOf { false }

/** A card clipped to `shape`. `ground`: opaque, for what floats. */
@Composable
fun Modifier.gGlassCard(shape: Shape = RoundedCornerShape(GRadius.md), tint: Color? = null, ground: Color? = null): Modifier = when {
    ground != null -> gCardDepth(shape).background(tint?.copy(alpha = 0.12f)?.compositeOver(ground) ?: ground, shape).clip(shape)
    LocalGInGlass.current || LocalGOnGlass.current ->
        background((tint ?: G.colors.ink).copy(alpha = if (tint != null) 0.12f else 0.05f), shape).clip(shape)
    else -> gGlass(GGlassDensity.Regular, shape)
        .then(if (tint != null) Modifier.background(tint.copy(alpha = 0.10f), shape) else Modifier).clip(shape)
}

/** The light on a card's top edge and the shade on its bottom one, over what it holds. */
@Composable
fun Modifier.gCardDepth(shape: Shape): Modifier {
    val light = G.colors.reliefHighlight
    val shade = G.colors.reliefShade
    return drawWithCache {
        val outline = shape.createOutline(size, layoutDirection, this).path()
        val edge = 1.5.dp.toPx()
        val top = Brush.verticalGradient(listOf(light, light.copy(alpha = 0f)), endY = edge)
        val bottom = Brush.verticalGradient(listOf(shade.copy(alpha = 0f), shade), startY = size.height - edge, endY = size.height)
        onDrawWithContent {
            drawContent()
            clipPath(outline) {
                drawRect(top, size = Size(size.width, edge))
                drawRect(bottom, Offset(0f, size.height - edge), Size(size.width, edge))
            }
        }
    }
}

@Composable
fun Modifier.gCard(): Modifier = gGlassPanel(GRadius.glass)

@Composable
fun Modifier.gGlassPanel(radius: Dp = 22.dp): Modifier = RoundedCornerShape(radius).let { gGlass(GGlassDensity.Regular, it).clip(it) }

@Composable
internal fun Modifier.gSelectedOnGlass(selected: Boolean, shape: Shape): Modifier = if (selected) gGlass(GGlassDensity.Thick, shape) else this

/** The fine line under a card's row, where lines are asked for (`LocalGRowDividers`). */
@Composable
fun Modifier.gRowDivider(show: Boolean = true): Modifier {
    if (!show || !LocalGRowDividers.current) return this
    val color = G.colors.hairline
    return drawBehind {
        val line = 1.dp.toPx()
        val inset = 16.dp.toPx()
        val start = if (layoutDirection == LayoutDirection.Ltr) inset else 0f
        drawRect(color, Offset(start, size.height - line), Size(size.width - inset, line))
    }
}
