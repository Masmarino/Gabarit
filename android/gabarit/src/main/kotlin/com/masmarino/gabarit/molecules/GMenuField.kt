package com.masmarino.gabarit

import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp

@Composable
private fun GMenuFace(text: String, open: Boolean, pressed: Boolean, modifier: Modifier) {
    val colors = G.colors
    val shape = RoundedCornerShape(GRadius.pill)
    Row(
        modifier.widthIn(max = 260.dp).heightIn(min = GControlMetrics.compact)
            .gControlGlass(shape, pressed).then(if (open) Modifier.border(1.5.dp, colors.accent, shape) else Modifier)
            .padding(start = 12.dp, end = 10.dp),
        verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        Text(text, style = G.type.body, color = colors.textPrimary, maxLines = 1, overflow = TextOverflow.Ellipsis,
            modifier = Modifier.weight(1f, fill = false))
        GIcon("chevron.up.chevron.down", size = 10f, weight = FontWeight.SemiBold, color = colors.textDiscret)
    }
}

/** A line of a choice's list: its name, a rust tick if it is the current choice. */
@Composable
fun GMenuRow(title: String, checked: Boolean, onClick: () -> Unit) {
    val colors = G.colors
    Row(
        Modifier.fillMaxWidth().semantics { selected = checked }
            .clickable(role = Role.RadioButton, onClick = onClick)
            .heightIn(min = GControlMetrics.touchTarget).padding(horizontal = 14.dp, vertical = 9.dp),
        verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        Text(title, style = G.type.body.copy(fontWeight = if (checked) FontWeight.SemiBold else FontWeight.Normal), color = colors.textPrimary,
            maxLines = 1, overflow = TextOverflow.Ellipsis, modifier = Modifier.weight(1f))
        GIcon("checkmark", size = 15f, weight = FontWeight.SemiBold, color = colors.accent, modifier = Modifier.alpha(if (checked) 1f else 0f))
    }
}

@Composable
internal fun <T> GMenuField(options: List<T>, selection: T, title: (T) -> String, onSelect: (T) -> Unit, label: String) {
    val colors = G.colors
    var open by remember { mutableStateOf(false) }
    val interaction = remember { MutableInteractionSource() }
    Box(Modifier.clip(RoundedCornerShape(GRadius.pill))) {
        GMenuFace(title(selection), open = open, pressed = interaction.gPressed(),
            modifier = Modifier.clickable(interaction, indication = null, role = Role.DropdownList) { open = !open }
                .semantics {
                    contentDescription = label
                    stateDescription = title(selection)
                })
        GDropdownMenu(open, { open = false }) {
            Column(Modifier.widthIn(min = 220.dp)) {
                options.forEach { option ->
                    GMenuRow(title(option), checked = option == selection) { open = false; onSelect(option) }
                }
            }
        }
    }
}
