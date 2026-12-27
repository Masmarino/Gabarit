package com.masmarino.gabarit

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/** Cut out of what is behind: an edge of `color` (the page's own) around a picture that overlaps another. */
fun Modifier.gCutout(color: Color, width: Dp, shape: Shape = CircleShape): Modifier = background(color, shape).padding(width)

/** A ring around a picture, `gap` from its outer edge to it; `color` null: its room is kept, nothing is drawn (nobody speaks). */
fun Modifier.gRing(color: Color?, width: Dp = 2.dp, shape: Shape = CircleShape, gap: Dp = width): Modifier =
    border(width, color ?: Color.Transparent, shape).padding(gap)

enum class GGradientWay { Down, Across, Corner }

fun Modifier.gGradientGround(from: Color, to: Color, way: GGradientWay = GGradientWay.Down): Modifier = background(
    when (way) {
        GGradientWay.Down -> Brush.verticalGradient(listOf(from, to))
        GGradientWay.Across -> Brush.horizontalGradient(listOf(from, to))
        GGradientWay.Corner -> Brush.linearGradient(listOf(from, to))
    },
)

/** The place of a picture that is not there yet, or that is yet to be chosen: the track's grey. */
@Composable
fun Modifier.gPlaceholder(radius: Dp = GRadius.md): Modifier = background(G.colors.track, RoundedCornerShape(radius))

/** A video on a dark stage (a call, a shared screen): clipped, on `ground`, a graphite line around it. */
fun Modifier.gStageFrame(ground: Color = Color.Black, radius: Dp = GRadius.lg): Modifier = RoundedCornerShape(radius).let {
    clip(it).background(ground).border(1.dp, GPalette.graphite700, it)
}

/** Where to hold a code in front of the camera. */
@Composable
fun GViewfinder(modifier: Modifier = Modifier, side: Dp = 240.dp) {
    Box(modifier.size(side).border(3.dp, Color.White.copy(alpha = 0.85f), RoundedCornerShape(24.dp)))
}
