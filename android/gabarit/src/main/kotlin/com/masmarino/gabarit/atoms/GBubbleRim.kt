package com.masmarino.gabarit

import androidx.compose.foundation.border
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.unit.dp

/** The glass's edge on a message's bubble, one's own and the others': a light along its top and its bottom. */
fun Modifier.gBubbleRim(shape: Shape): Modifier = border(
    1.dp,
    Brush.verticalGradient(0f to Color.White.copy(alpha = 0.40f), 0.12f to Color.White.copy(alpha = 0.10f),
        0.88f to Color.White.copy(alpha = 0.10f), 1f to Color.White.copy(alpha = 0.28f)),
    shape,
)
