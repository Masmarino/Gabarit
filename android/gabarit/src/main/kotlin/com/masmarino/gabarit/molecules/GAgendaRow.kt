package com.masmarino.gabarit

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp

/** An appointment: its calendar's bar of colour, its title, its hours and place, when it is (`now`: in the accent). */
@Composable
fun GAgendaRow(title: String, detail: String, time: String, color: Color, modifier: Modifier = Modifier, now: Boolean = false, clickLabel: String? = null,
               onClick: (() -> Unit)? = null) {
    val colors = G.colors
    Row(modifier.fillMaxWidth().then(if (onClick != null) Modifier.clickable(role = Role.Button, onClickLabel = clickLabel, onClick = onClick) else Modifier)
        .padding(horizontal = 16.dp, vertical = 10.dp), horizontalArrangement = Arrangement.spacedBy(12.dp), verticalAlignment = Alignment.CenterVertically) {
        GColorBar(color, Modifier.height(40.dp))
        Column(Modifier.weight(1f)) {
            Text(title, style = G.type.body.copy(fontWeight = FontWeight.Medium), color = colors.textPrimary, maxLines = 2)
            Text(detail, style = G.type.footnote, color = colors.textSecondary, maxLines = 1)
        }
        Text(time, style = G.type.caption.copy(fontWeight = FontWeight.SemiBold), color = if (now) colors.accentText else colors.textDiscret)
    }
}

/** The next appointment, put forward: when it is, its title larger, its hours and place. */
@Composable
fun GAgendaHighlight(title: String, detail: String, time: String, color: Color, modifier: Modifier = Modifier) {
    val colors = G.colors
    Row(modifier.fillMaxWidth().padding(16.dp), horizontalArrangement = Arrangement.spacedBy(12.dp)) {
        GColorBar(color, Modifier.height(64.dp), width = 4.dp)
        Column(verticalArrangement = Arrangement.spacedBy(3.dp)) {
            Text(time, style = G.type.caption2.copy(fontWeight = FontWeight.Bold), color = colors.accentText)
            Text(title, style = G.type.title3.copy(fontWeight = FontWeight.SemiBold), color = colors.textPrimary, maxLines = 2)
            Text(detail, style = G.type.callout, color = colors.textSecondary, maxLines = 2)
        }
    }
}
