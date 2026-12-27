package com.masmarino.gabarit

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.key.type
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp

/** A bubble menu's line: an icon and its name; red if it destroys; `checked`: a rust tick on the right (always room). */
@Composable
fun GMenuItem(title: String, icon: String, onClick: () -> Unit, destructive: Boolean = false, checked: Boolean? = null) {
    val colors = G.colors
    val tint = if (destructive) colors.errorText else colors.textPrimary
    Row(Modifier.fillMaxWidth().heightIn(min = GControlMetrics.touchTarget).semantics { if (checked != null) selected = checked }
        .clickable(role = Role.Button, onClick = onClick).padding(horizontal = 14.dp, vertical = 12.dp),
        verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
        Box(Modifier.width(20.dp), contentAlignment = Alignment.Center) { GIcon(icon, size = 15f, color = tint) }
        Text(title, style = G.type.body, color = tint, modifier = Modifier.weight(1f))
        if (checked != null) {
            Box(Modifier.width(16.dp)) { if (checked) GIcon("checkmark", size = 15f, weight = FontWeight.SemiBold, color = colors.accent) }
        }
    }
}
