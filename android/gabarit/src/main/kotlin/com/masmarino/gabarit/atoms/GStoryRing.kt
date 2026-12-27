package com.masmarino.gabarit

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/** A photo in its ring: `fresh` true (something new, in the accent), false (all seen, in grey), null (no ring). `busy`: being sent. */
@Composable
fun GStoryRing(fresh: Boolean?, modifier: Modifier = Modifier, size: Dp = 62.dp, busy: Boolean = false, content: @Composable () -> Unit) {
    val colors = G.colors
    Box(modifier.size(size), contentAlignment = Alignment.Center) {
        when (fresh) {
            true -> Box(Modifier.size(size).border(3.dp, Brush.sweepGradient(listOf(colors.accent, GTone.Warning.base, colors.accent)), CircleShape))
            false -> Box(Modifier.size(size).border(2.dp, colors.textDiscret.copy(alpha = 0.5f), CircleShape))
            null -> {}
        }
        content()
        if (busy) Box(Modifier.size(size - 8.dp).background(Color.Black.copy(alpha = 0.35f), CircleShape), contentAlignment = Alignment.Center) {
            GSpinner(size = 22.dp, color = Color.White)
        }
    }
}

/** Where one is in a series played over a picture: a bar per piece, those before `index` full, that one filling up (`progress`, 0 to 1). */
@Composable
fun GSegmentedProgress(count: Int, index: Int, progress: Float, modifier: Modifier = Modifier) {
    Row(modifier, horizontalArrangement = Arrangement.spacedBy(4.dp)) {
        repeat(count) { i ->
            Box(Modifier.weight(1f).height(3.dp).clip(CircleShape).background(Color.White.copy(alpha = 0.35f))) {
                Box(Modifier.fillMaxHeight().fillMaxWidth(if (i < index) 1f else if (i == index) progress.coerceIn(0f, 1f) else 0f).background(Color.White))
            }
        }
    }
}
