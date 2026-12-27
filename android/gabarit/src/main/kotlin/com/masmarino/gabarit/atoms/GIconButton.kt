package com.masmarino.gabarit

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp

/** A round icon button on the page; `glass` false: no ground, a veil while pressed. */
@Composable
fun GIconButton(icon: String, title: String, onClick: () -> Unit, modifier: Modifier = Modifier, enabled: Boolean = true,
                tint: Color = G.colors.textSecondary, size: Float = 17f, glass: Boolean = true) {
    val interaction = remember { MutableInteractionSource() }
    val pressed = interaction.gPressed()
    val lens = glass && gControlPlace() != GControlPlace.Liquid
    Box(
        modifier.size(GControlMetrics.touchTarget).alpha(if (enabled) 1f else GOpacity.disabled)
            .then(if (lens) Modifier else Modifier.clip(CircleShape).background(if (pressed) G.colors.press else Color.Transparent))
            .clickable(interaction, indication = null, enabled = enabled, role = Role.Button, onClick = onClick)
            .semantics { contentDescription = title },
        contentAlignment = Alignment.Center,
    ) {
        if (lens) Box(Modifier.size(38.dp).gControlGlass(CircleShape, pressed), contentAlignment = Alignment.Center) { GIcon(icon, size = size, color = tint) }
        else GIcon(icon, size = size, color = tint)
    }
}

@Composable
internal fun GCloseButton(title: String, onClick: () -> Unit) {
    val colors = G.colors
    val interaction = remember { MutableInteractionSource() }
    val pressed = interaction.gPressed()
    val ring = gControlPlace() == GControlPlace.Liquid
    val face = if (ring) Modifier.size(28.dp).gPressTrace(CircleShape, pressed).clip(CircleShape)
        .background(if (pressed) colors.press else Color.Transparent).border(1.dp, colors.hairline, CircleShape)
    else Modifier.size(30.dp).gControlGlass(CircleShape, pressed)
    Box(
        Modifier.size(GControlMetrics.touchTarget)
            .clickable(interaction, indication = null, role = Role.Button, onClick = onClick)
            .semantics { contentDescription = title },
        contentAlignment = Alignment.Center,
    ) {
        Box(face, contentAlignment = Alignment.Center) {
            GIcon("xmark", size = 11f, weight = FontWeight.Bold, color = if (ring) colors.textSecondary else colors.ink2)
        }
    }
}
