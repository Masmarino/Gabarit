package com.masmarino.gabarit

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.selection.toggleable
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp

/** A row one ticks (a role, a label): a dot of its colour, its name, a tick once it is given. */
@Composable
fun GCheckRow(title: String, checked: Boolean, color: Color, modifier: Modifier = Modifier, onToggle: () -> Unit) {
    Row(modifier.fillMaxWidth().toggleable(checked, role = Role.Checkbox) { onToggle() }.padding(start = 28.dp, end = 16.dp, top = 11.dp, bottom = 11.dp),
        verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
        GDot(color, size = 10.dp)
        Text(title, style = G.type.body, color = G.colors.textPrimary, modifier = Modifier.weight(1f))
        if (checked) GIcon("checkmark", null, tint = G.colors.accent, modifier = Modifier.size(20.dp))
    }
}
