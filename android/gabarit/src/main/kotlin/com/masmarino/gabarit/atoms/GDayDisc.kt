package com.masmarino.gabarit

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.unit.Dp

/** A day's number, in a disc of the accent once `marked` (today, the chosen day). */
@Composable
fun GDayDisc(text: String, marked: Boolean, size: Dp, style: TextStyle, modifier: Modifier = Modifier, color: Color = G.colors.textPrimary,
             markedColor: Color = G.colors.onPrimary) {
    Box(modifier.size(size).then(if (marked) Modifier.background(G.colors.accent, CircleShape) else Modifier), contentAlignment = Alignment.Center) {
        Text(text, style = style, color = if (marked) markedColor else color)
    }
}
