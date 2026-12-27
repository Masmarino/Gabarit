package com.masmarino.gabarit

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp

/** A page's picture: its icon in a tile, in fine frames that fade outwards (a welcome, a first step). */
@Composable
fun GFramedSymbol(icon: String, modifier: Modifier = Modifier) {
    val colors = G.colors
    Box(modifier, contentAlignment = Alignment.Center) {
        for (frame in 2 downTo 1) {
            val shape = RoundedCornerShape(GRadius.lg + (8 * frame).dp)
            Box(Modifier.size((112 + 36 * frame).dp).border(1.dp, colors.hairline.copy(alpha = colors.hairline.alpha * (1 - frame * 0.3f)), shape))
        }
        val shape = RoundedCornerShape(GRadius.lg)
        Box(Modifier.size(112.dp).background(colors.surface, shape).border(1.dp, colors.accent.copy(alpha = 0.45f), shape), contentAlignment = Alignment.Center) {
            GIcon(icon, null, tint = colors.accent, modifier = Modifier.size(48.dp))
        }
    }
}
