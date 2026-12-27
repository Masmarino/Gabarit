package com.masmarino.gabarit

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.ripple
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/** Takes the touch target up to 48, not the drawing: before `size`, with nothing that clips it. */
@Composable
fun Modifier.gSmallTarget(onClick: () -> Unit): Modifier =
    clickable(interactionSource = null, indication = ripple(bounded = false, radius = 22.dp), role = Role.Button, onClick = onClick)

/** A round icon button on a plain `ground`, the icon `inset` from its edge. `small`: its touch target goes up to 48. */
@Composable
fun GDiscButton(icon: String, title: String, onClick: () -> Unit, modifier: Modifier = Modifier, size: Dp = 24.dp, inset: Dp = 5.dp,
                tint: Color = G.colors.textSecondary, ground: Color = Color.Transparent, small: Boolean = false, rim: Color? = null,
                shape: Shape = CircleShape) {
    GIcon(icon, title, tint = tint, modifier = modifier
        .then(if (small) Modifier.gSmallTarget(onClick) else Modifier).size(size).background(ground, shape)
        .then(if (rim == null) Modifier else Modifier.border(2.dp, rim, shape))
        .then(if (small) Modifier else Modifier.clip(shape).clickable(role = Role.Button, onClick = onClick)).padding(inset))
}

/** An icon alone in a square touch target with soft corners (a header's, a row's), greyed when it can do nothing. */
@Composable
fun GQuietButton(icon: String, title: String, onClick: () -> Unit, modifier: Modifier = Modifier, size: Dp = GControlMetrics.touchTarget, iconSize: Dp = 22.dp,
                 enabled: Boolean = true, tint: Color = G.colors.textSecondary) {
    Box(modifier.size(size).clip(RoundedCornerShape(GRadius.sm)).clickable(enabled = enabled, role = Role.Button, onClickLabel = title, onClick = onClick),
        contentAlignment = Alignment.Center) {
        GIcon(icon, title, tint = if (enabled) tint else G.colors.textDiscret.copy(alpha = 0.4f), modifier = Modifier.size(iconSize))
    }
}

/** A round button laid on a picture or a video: its grey is seen on black as on a light image. */
@Composable
fun GOverMediaButton(icon: String, title: String, modifier: Modifier = Modifier, onClick: () -> Unit) {
    Box(modifier.size(GControlMetrics.touchTarget).clip(CircleShape).background(Color(0xFF2C2C2E).copy(alpha = 0.75f)).clickable(role = Role.Button, onClick = onClick),
        contentAlignment = Alignment.Center) {
        GIcon(icon, title, tint = Color.White, modifier = Modifier.size(20.dp))
    }
}
