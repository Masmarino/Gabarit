package com.masmarino.gabarit

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color

/** The veil behind what comes over the page: it takes the touches (`onClick` closes what is over it). */
@Composable
fun GScrim(modifier: Modifier = Modifier, color: Color = Color.Black.copy(alpha = 0.2f), onClick: () -> Unit) {
    Box(modifier.fillMaxSize().background(color).clickable(remember { MutableInteractionSource() }, indication = null, onClick = onClick))
}
