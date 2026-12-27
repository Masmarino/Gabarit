package com.masmarino.gabarit

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.scale
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/** The microphone beside a message's field: on liquid glass, then red and larger while recording. `modifier`: its gestures. */
@Composable
fun GRecordDisc(recording: Boolean, title: String, size: Dp, modifier: Modifier = Modifier, backdrop: GBackdrop? = null) {
    Box(Modifier.size(size).scale(if (recording) 1.12f else 1f)
        .then(if (recording) Modifier.background(GTone.Error.base, CircleShape) else Modifier.gLiquidGlass(CircleShape, backdrop, keepGlass = true))
        .clip(CircleShape).then(modifier), contentAlignment = Alignment.Center) {
        GIcon(if (recording) "stop" else "mic", title, tint = if (recording) Color.White else G.colors.ink, modifier = Modifier.size(22.dp))
    }
}

/** In place of the send button: how long until one can write again. */
@Composable
fun GWaitDisc(text: String, size: Dp, modifier: Modifier = Modifier, backdrop: GBackdrop? = null) {
    Box(modifier.size(size).gLiquidGlass(CircleShape, backdrop, keepGlass = true), contentAlignment = Alignment.Center) {
        Text(text, style = G.type.caption.copy(fontWeight = FontWeight.SemiBold), color = G.colors.textSecondary)
    }
}
