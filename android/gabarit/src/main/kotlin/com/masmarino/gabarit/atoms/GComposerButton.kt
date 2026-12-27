package com.masmarino.gabarit

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/** A round button beside a message's field, `size` (the field's height): an icon on liquid glass. */
@Composable
fun GComposerButton(icon: String, title: String, size: Dp, modifier: Modifier = Modifier, tint: Color = G.colors.ink2, backdrop: GBackdrop? = null,
                    onClick: () -> Unit) {
    Box(modifier.size(size).gLiquidGlass(CircleShape, backdrop, keepGlass = true).clip(CircleShape).clickable(role = Role.Button, onClick = onClick)
        .semantics { contentDescription = title }, contentAlignment = Alignment.Center) {
        GIcon(icon, size = 20f, color = tint)
    }
}

/** What sends (or stops, or validates): an icon on a plain disc of `ground`. `lifted`: a soft shadow, without the glass's light. */
@Composable
fun GSendButton(icon: String, title: String, size: Dp, modifier: Modifier = Modifier, ground: Color = G.colors.accent, tint: Color = G.onAccent,
                inset: Dp = 11.dp, lifted: Boolean = false, onClick: () -> Unit) {
    GIcon(icon, title, tint = tint, modifier = modifier.size(size).then(if (lifted) Modifier.gDarkLift() else Modifier)
        .background(ground, CircleShape).clip(CircleShape).clickable(role = Role.Button, onClick = onClick).padding(inset))
}

/** A dark button's soft shadow, without the edge of light that would cut its top. */
private fun Modifier.gDarkLift(shape: Shape = CircleShape): Modifier =
    this.shadow(5.dp, shape, clip = false, ambientColor = Color.Black.copy(alpha = 0.25f), spotColor = Color.Black.copy(alpha = 0.3f))
