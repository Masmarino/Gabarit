package com.masmarino.gabarit

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.LocalContentColor
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.RoundRect
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.clipPath
import androidx.compose.ui.unit.dp

private const val HOLLOW_FILL = 0.05f

/** How dense a panel is: a large panel, a card, a sheet. */
enum class GGlassDensity { Thin, Regular, Thick }

/** Whether what is below lies on a panel: provide it around what a `Modifier.gGlass` holds. */
val LocalGOnGlass = staticCompositionLocalOf { false }

/** A panel behind this view; clip what it holds yourself if it may overflow. */
@Composable
fun Modifier.gGlass(density: GGlassDensity = GGlassDensity.Regular, shape: Shape = RoundedCornerShape(GRadius.glass)): Modifier =
    gFlatSurface(shape, gFlatFill(density))

/** A panel holding a column, clipped to its corners. */
@Composable
fun GGlass(
    modifier: Modifier = Modifier,
    density: GGlassDensity = GGlassDensity.Regular,
    shape: Shape = RoundedCornerShape(GRadius.glass),
    content: @Composable ColumnScope.() -> Unit,
) {
    Column(modifier.gGlass(density, shape).clip(shape)) {
        CompositionLocalProvider(LocalContentColor provides G.colors.ink, LocalGOnGlass provides true) { content() }
    }
}

/** A field's hollow behind this view. */
@Composable
fun Modifier.gGlassHollow(shape: Shape): Modifier = gFlatSurface(shape, G.colors.ink.copy(alpha = HOLLOW_FILL))

internal fun gSliceShape(first: Boolean, last: Boolean): RoundedCornerShape {
    val top = if (first) GRadius.glass else 0.dp
    val bottom = if (last) GRadius.glass else 0.dp
    return RoundedCornerShape(topStart = top, topEnd = top, bottomStart = bottom, bottomEnd = bottom)
}

/** A slice of a card laid row by row in a lazy list: the whole card's fill and hairline, cut to the slice. */
@Composable
internal fun Modifier.gGlassSlice(first: Boolean, last: Boolean): Modifier {
    val fill = gFlatFill(GGlassDensity.Regular)
    val hairline = gFlatLine()
    return drawWithCache {
        val slice = gSliceShape(first, last).createOutline(size, layoutDirection, this).path()
        val radius = GRadius.glass.toPx()
        val line = gHairline.toPx()
        val top = if (first) line / 2 else -radius * 2
        val bottom = if (last) size.height - line / 2 else size.height + radius * 2
        val card = Path().apply { addRoundRect(RoundRect(line / 2, top, size.width - line / 2, bottom, CornerRadius(radius))) }
        onDrawBehind {
            clipPath(slice) {
                drawRect(fill)
                drawPath(card, hairline, style = Stroke(line))
            }
        }
    }
}
