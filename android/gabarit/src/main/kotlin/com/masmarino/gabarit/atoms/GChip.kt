package com.masmarino.gabarit

import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp

@Composable
fun GChip(title: String, selected: Boolean, onClick: () -> Unit) {
    val colors = G.colors
    val shape = RoundedCornerShape(GRadius.pill)
    val interaction = remember { MutableInteractionSource() }
    val pressed = interaction.gPressed()
    val tint = gProminent(gChosenAccent())
    Box(
        Modifier.heightIn(min = GControlMetrics.compact)
            .gControlGlass(shape, pressed, if (selected) tint else Color.Transparent, thin = !selected).clip(shape)
            .semantics { this.selected = selected }
            .clickable(interaction, indication = null, role = Role.RadioButton, onClick = onClick)
            .padding(horizontal = 14.dp),
        contentAlignment = Alignment.Center,
    ) {
        Text(title, style = G.type.callout.copy(fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Medium),
            color = if (selected) gInkOnTint(tint) else colors.ink2, maxLines = 1)
    }
}
