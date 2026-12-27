package com.masmarino.gabarit

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp

/** A choice in a list (its check at the end), with a button in front to try it: hear it, feel it. */
@Composable
fun GTryRow(title: String, selected: Boolean, tryIcon: String?, tryTitle: String, modifier: Modifier = Modifier, divider: Boolean = false, onSelect: () -> Unit, onTry: () -> Unit) {
    val colors = G.colors
    Row(modifier.fillMaxWidth().then(if (divider && LocalGRowDividers.current) Modifier.drawBehind {
        drawLine(colors.hairline, Offset(56.dp.toPx(), size.height), Offset(size.width, size.height), 1.dp.toPx())
    } else Modifier)
        .semantics { this.selected = selected }.clickable(role = Role.RadioButton, onClick = onSelect).padding(start = 8.dp, end = 16.dp, top = 2.dp, bottom = 2.dp),
        verticalAlignment = Alignment.CenterVertically) {
        Box(Modifier.size(GControlMetrics.touchTarget).clip(CircleShape).then(if (tryIcon != null) Modifier.clickable(role = Role.Button, onClick = onTry) else Modifier),
            contentAlignment = Alignment.Center) {
            if (tryIcon != null) GIcon(tryIcon, tryTitle, Modifier.size(18.dp), tint = colors.accentText)
        }
        Text(title, style = G.type.body, color = colors.textPrimary, modifier = Modifier.weight(1f).padding(start = 4.dp, top = 10.dp, bottom = 10.dp))
        if (selected) GIcon("checkmark", null, Modifier.size(16.dp), tint = colors.accent)
    }
}
