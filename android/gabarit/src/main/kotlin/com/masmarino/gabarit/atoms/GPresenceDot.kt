package com.masmarino.gabarit

import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

enum class GPresence {
    Online, Away, Busy, Offline;

    val color: Color
        @Composable get() = when (this) {
            Online -> G.colors.success
            Away -> G.colors.warning
            Busy -> G.colors.error
            Offline -> G.colors.textDiscret
        }
}

/** The dot of a presence, `size` across its rim, which takes the colour behind it (`rim`): a bar when busy, hollow when away from it all. */
@Composable
fun GPresenceDot(presence: GPresence, size: Dp, rim: Color, description: String, modifier: Modifier = Modifier) {
    val color by animateColorAsState(presence.color, tween(350), label = "presence")
    Box(
        modifier.size(size).background(rim, CircleShape).padding(size * 0.16f).background(color, CircleShape)
            .semantics { contentDescription = description },
        contentAlignment = Alignment.Center,
    ) {
        when (presence) {
            GPresence.Busy -> Box(Modifier.size(width = size * 0.4f, height = size * 0.13f).background(rim, RoundedCornerShape(50)))
            GPresence.Offline -> Box(Modifier.size(size * 0.3f).background(rim, CircleShape))
            else -> {}
        }
    }
}

/** The dot's size on an avatar of `size`. */
private fun gPresenceDotSize(size: Dp): Dp = (size * 0.34f).coerceIn(10.dp, 22.dp)

/** An avatar of `size` and its presence at its bottom end (null: no dot); the dot comes and goes softly. */
@Composable
fun GPresenceBadge(presence: GPresence?, description: String, size: Dp, rim: Color, modifier: Modifier = Modifier, avatar: @Composable () -> Unit) {
    var last by remember { mutableStateOf((presence ?: GPresence.Online) to description) }
    if (presence != null) last = presence to description
    val shown by animateFloatAsState(if (presence != null) 1f else 0f, tween(300), label = "presence dot")
    Box(modifier) {
        avatar()
        if (shown > 0f) {
            GPresenceDot(last.first, gPresenceDotSize(size), rim, last.second,
                Modifier.align(Alignment.BottomEnd).graphicsLayer { scaleX = shown; scaleY = shown; alpha = shown })
        }
    }
}
