package com.masmarino.gabarit

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/** The fine rim laid on a picture or a video. */
@Composable
fun GMediaRim(radius: Dp, modifier: Modifier = Modifier) {
    Box(modifier.border(1.dp, G.colors.hairline, RoundedCornerShape(radius)))
}

/** The veil over a picture that is being sent, and how much of it has gone (0 to 1). */
@Composable
fun GMediaProgress(progress: Float, modifier: Modifier = Modifier) {
    Box(modifier.background(Color.Black.copy(alpha = 0.35f)), contentAlignment = Alignment.Center) { GSpinner(size = 28.dp, color = Color.White, progress = progress) }
}

/** The disc that says a picture is a video to play. `rim`: a trace of light around it. */
@Composable
fun GMediaPlay(size: Dp, iconSize: Dp, modifier: Modifier = Modifier, veil: Float = 0.4f, rim: Boolean = false, description: String? = null) {
    Box(modifier.size(size).background(Color.Black.copy(alpha = veil), CircleShape)
        .then(if (rim) Modifier.border(1.dp, Color.White.copy(alpha = 0.4f), CircleShape) else Modifier), contentAlignment = Alignment.Center) {
        GIcon("play", description, tint = Color.White, modifier = Modifier.size(iconSize))
    }
}

/** A word on a picture (its kind, its length, its size), white on a dark veil. */
@Composable
fun GMediaLabel(text: String, modifier: Modifier = Modifier, icon: String? = null, veil: Float = 0.5f, shape: Shape = CircleShape,
                style: TextStyle = G.type.caption2.copy(fontWeight = FontWeight.SemiBold), padding: PaddingValues = PaddingValues(horizontal = 7.dp, vertical = 2.dp)) {
    Row(modifier.background(Color.Black.copy(alpha = veil), shape).padding(padding),
        verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(4.dp)) {
        if (icon != null) GIcon(icon, null, tint = Color.White, modifier = Modifier.size(14.dp))
        Text(text, style = style, color = Color.White)
    }
}

/** A picture to see once: a ring says whether it was `opened`, or how much of it has gone (`sending`, 0 to 1). */
@Composable
fun GViewOnceRow(title: String, detail: String, icon: String, opened: Boolean, color: Color, modifier: Modifier = Modifier, sending: Float? = null) {
    Row(modifier.padding(horizontal = 14.dp, vertical = 9.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
        if (sending != null) Box(Modifier.size(26.dp), contentAlignment = Alignment.Center) { GSpinner(size = 24.dp, color = color, progress = sending) }
        else GDashedRing(if (opened) "checkmark" else icon, color, dashed = !opened)
        Column {
            Text(title, style = G.type.callout.copy(fontWeight = FontWeight.Medium), color = color)
            Text(detail, style = G.type.caption2, color = color.copy(alpha = 0.75f))
        }
    }
}

/** A capsule over a picture or a video, that does something (none: that says something). */
@Composable
fun GOverMediaCapsule(text: String, modifier: Modifier = Modifier, icon: String? = null, trailingIcon: String? = null, iconSize: Dp = 16.dp,
                      ground: Color = Color.Black.copy(alpha = 0.55f), color: Color = Color.White, padding: PaddingValues = PaddingValues(horizontal = 12.dp),
                      clickLabel: String? = null, onClick: (() -> Unit)? = null) {
    Row(modifier.clip(CircleShape).background(ground)
        .then(if (onClick != null) Modifier.clickable(role = Role.Button, onClickLabel = clickLabel, onClick = onClick) else Modifier).padding(padding),
        verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
        if (icon != null) GIcon(icon, null, tint = color, modifier = Modifier.size(iconSize))
        Text(text, style = G.type.callout.copy(fontWeight = FontWeight.SemiBold), color = color, maxLines = 1, overflow = TextOverflow.Ellipsis)
        if (trailingIcon != null) GIcon(trailingIcon, null, tint = color, modifier = Modifier.size(18.dp))
    }
}

/** A picture in a wall of them (a GIF), that sends it; `busy`: veiled while it goes. */
@Composable
fun GMediaTile(ratio: Float, clickLabel: String, modifier: Modifier = Modifier, busy: Boolean = false, onClick: () -> Unit, content: @Composable BoxScope.() -> Unit) {
    Box(modifier.fillMaxWidth().aspectRatio(ratio).clip(RoundedCornerShape(10.dp)).background(G.colors.track)
        .clickable(role = Role.Button, onClickLabel = clickLabel, onClick = onClick), contentAlignment = Alignment.Center) {
        content()
        if (busy) {
            Box(Modifier.matchParentSize().background(Color.Black.copy(alpha = 0.35f)))
            GSpinner(size = 28.dp, color = Color.White)
        }
    }
}
