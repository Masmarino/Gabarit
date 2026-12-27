package com.masmarino.gabarit

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp

/** A stretch of a scale (a day's lowest to its highest), from `start` to `end` (0 to 1), in the scale's colours. */
@Composable
fun GRangeBar(start: Float, end: Float, colors: List<Color>, modifier: Modifier = Modifier) {
    val shape = RoundedCornerShape(3.dp)
    BoxWithConstraints(modifier.height(5.dp).clip(shape).background(G.colors.hairline)) {
        Box(Modifier.offset(x = maxWidth * start).width(maxOf(6.dp, maxWidth * (end - start))).height(5.dp).clip(shape)
            .background(Brush.horizontalGradient(colors)))
    }
}
