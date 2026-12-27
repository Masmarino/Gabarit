package com.masmarino.gabarit

import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.size
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/** `progress`: how far it is, from 0 to 1; null: unknown. */
@Composable
fun GSpinner(modifier: Modifier = Modifier, size: Dp = 20.dp, color: Color = G.colors.accent, progress: Float? = null) {
    if (progress == null) CircularProgressIndicator(modifier.size(size), color = color, strokeWidth = 2.dp, trackColor = Color.Transparent)
    else CircularProgressIndicator({ progress }, modifier.size(size), color = color, strokeWidth = 2.dp, trackColor = color.copy(alpha = 0.2f))
}

/** `progress`: how far it is, from 0 to 1; null: unknown. */
@Composable
fun GProgressBar(progress: Float?, modifier: Modifier = Modifier) {
    val colors = G.colors
    if (progress == null) LinearProgressIndicator(modifier.fillMaxWidth(), color = colors.accent, trackColor = colors.track, gapSize = 0.dp)
    else LinearProgressIndicator({ progress }, modifier.fillMaxWidth(), color = colors.accent, trackColor = colors.track, gapSize = 0.dp,
        drawStopIndicator = {})
}
