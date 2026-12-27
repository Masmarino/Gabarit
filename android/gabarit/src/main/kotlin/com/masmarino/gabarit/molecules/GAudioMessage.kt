package com.masmarino.gabarit

import androidx.compose.animation.core.FastOutSlowInEasing
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/** The disc that plays a sound or a video, or shows it is on its way (`loading`: a ring, `progress` of it). */
@Composable
fun GPlayDisc(playing: Boolean, loading: Boolean, onClick: () -> Unit, size: Dp, iconSize: Dp, ground: Color, tint: Color, clickLabel: String,
              modifier: Modifier = Modifier, description: String? = null, progress: Float = 0f, ringSize: Dp = 18.dp) {
    Box(modifier.size(size).background(ground, CircleShape).clip(CircleShape).clickable(role = Role.Button, onClickLabel = clickLabel, onClick = onClick)
        .then(if (description == null) Modifier else Modifier.semantics { contentDescription = description }), contentAlignment = Alignment.Center) {
        if (loading) GSpinner(size = ringSize, color = tint, progress = progress)
        else GIcon(if (playing) "pause" else "play", null, tint = tint, modifier = Modifier.size(iconSize))
    }
}

/** How fast it plays ("1.5×"), a small capsule of `ink`; a touch changes it. */
@Composable
fun GSpeedChip(text: String, ink: Color, modifier: Modifier = Modifier, clickLabel: String? = null, onClick: () -> Unit) {
    Text(text, style = G.type.caption2.copy(fontWeight = FontWeight.Bold), color = ink,
        modifier = modifier.clip(CircleShape).background(ink.copy(alpha = 0.15f)).clickable(role = Role.Button, onClickLabel = clickLabel, onClick = onClick)
            .padding(horizontal = 6.dp, vertical = 3.dp))
}

@Composable
private fun GRecordingDot(modifier: Modifier = Modifier, color: Color = GTone.Error.base) {
    val blink = rememberInfiniteTransition(label = "recording")
    val opacity by blink.animateFloat(1f, 0.3f, infiniteRepeatable(tween(600, easing = FastOutSlowInEasing), RepeatMode.Reverse), label = "dot")
    Box(modifier.size(9.dp).graphicsLayer { alpha = opacity }.background(color, CircleShape))
}

/** In the field's place while a voice message is recorded, then while it is played back. */
@Composable
fun GRecordingBar(recording: Boolean, playing: Boolean, playTitle: String, time: String, levels: List<Int>, height: Dp, modifier: Modifier = Modifier,
                  backdrop: GBackdrop? = null, onPlay: () -> Unit) {
    val ink = G.colors.textPrimary
    Row(modifier.heightIn(min = height).gLiquidGlass(RoundedCornerShape(height / 2), backdrop, keepGlass = true).padding(horizontal = 14.dp),
        verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
        if (recording) GRecordingDot()
        else GIcon(if (playing) "pause" else "play", playTitle, tint = ink, modifier = Modifier.gSmallTarget(onPlay).size(24.dp))
        Text(time, style = G.type.callout, color = ink)
        GWaveform(levels, 1f, ink.copy(alpha = 0.7f), ink.copy(alpha = 0.7f), if (recording) 50 else 40, Modifier.weight(1f).height(24.dp))
    }
}
