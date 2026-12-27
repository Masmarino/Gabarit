package com.masmarino.gabarit

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/** A settings section's coloured tile: a gradient of its colour, the icon in white. */
@Composable
fun GIconTile(icon: String, color: Color, size: Dp = 30.dp) {
    val shape = RoundedCornerShape(if (size <= 40.dp) GRadius.md else GRadius.row)
    Box(
        Modifier.size(size).background(Brush.linearGradient(listOf(color.copy(alpha = 0.95f), color.copy(alpha = 0.6f))), shape)
            .border(0.6.dp, Color.White.copy(alpha = 0.3f), shape),
        contentAlignment = Alignment.Center,
    ) { GIcon(icon, null, Modifier.size(size * 0.55f), tint = Color.White) }
}
