package com.masmarino.gabarit

import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/** Where a dragged tile would go: before this one, after it, or in it. */
enum class GDropPlace { Before, After, Inside }

/** Shows it on the tile: a line in the middle of the gap between two tiles (`gap`), or a frame around it. */
fun Modifier.gDropMark(place: GDropPlace?, color: Color, radius: Dp, gap: Dp = 10.dp): Modifier = drawWithContent {
    drawContent()
    when (place) {
        GDropPlace.Before, GDropPlace.After -> {
            val half = gap.toPx() / 2
            val y = if (place == GDropPlace.Before) -half else size.height + half
            drawRoundRect(color, Offset(2.dp.toPx(), y - 1.5.dp.toPx()), Size(size.width - 4.dp.toPx(), 3.dp.toPx()), CornerRadius(1.5.dp.toPx()))
        }
        GDropPlace.Inside -> drawRoundRect(color, cornerRadius = CornerRadius(radius.toPx()), style = Stroke(2.dp.toPx()))
        null -> {}
    }
}
