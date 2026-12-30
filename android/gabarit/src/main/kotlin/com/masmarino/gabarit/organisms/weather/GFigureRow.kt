package com.masmarino.gabarit

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp

/** A measure in one line, which shows itself on the curve above when chosen. */
@Composable
fun GFigureRow(title: String, value: String, note: String, chosen: Boolean, onClick: () -> Unit, modifier: Modifier = Modifier) {
    val colors = G.colors
    val style = G.type.callout
    Row(
        modifier.fillMaxWidth().heightIn(min = 44.dp).clip(RoundedCornerShape(GRadius.glass))
            .background(if (chosen) colors.textPrimary.copy(alpha = 0.07f) else Color.Transparent)
            .selectable(chosen, role = Role.Tab, onClick = onClick).padding(horizontal = 12.dp, vertical = 6.dp),
        horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(title, style = style.copy(fontWeight = if (chosen) FontWeight.SemiBold else FontWeight.Normal), color = colors.textPrimary, maxLines = 1,
            overflow = TextOverflow.Ellipsis)
        // The note goes under the value when the letters are large.
        FlowRow(Modifier.weight(1f), horizontalArrangement = Arrangement.spacedBy(8.dp, Alignment.End)) {
            Text(value, style = style.copy(fontWeight = FontWeight.SemiBold), color = colors.textPrimary, maxLines = 1)
            if (note.isNotEmpty()) Text(note, style = style, color = colors.textSecondary, maxLines = 1, overflow = TextOverflow.Ellipsis)
        }
    }
}
