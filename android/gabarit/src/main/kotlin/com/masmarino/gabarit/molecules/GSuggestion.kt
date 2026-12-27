package com.masmarino.gabarit

import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp

/** Something to ask the assistant, in one touch: its icon above a few words, on glass. */
@Composable
fun GIdea(text: String, icon: String, modifier: Modifier = Modifier, onClick: () -> Unit) {
    val colors = G.colors
    Column(modifier.heightIn(min = 112.dp).gGlassCard(RoundedCornerShape(GRadius.lg)).clickable(role = Role.Button, onClick = onClick).padding(14.dp),
        verticalArrangement = Arrangement.spacedBy(10.dp)) {
        GIcon(icon, null, tint = colors.accent, modifier = Modifier.size(22.dp))
        Text(text, style = G.type.callout, color = colors.textPrimary)
    }
}

/** What the assistant offers to do; once `done`, `undoTitle` takes it back. `warning`: what to know before accepting. */
@Composable
fun GSuggestion(title: String, detail: String, icon: String, done: Boolean, onAccept: () -> Unit, dismissTitle: String, onDismiss: () -> Unit,
                modifier: Modifier = Modifier, warning: String? = null, undoTitle: String? = null, onUndo: () -> Unit = {}) {
    val colors = G.colors
    Row(
        modifier.widthIn(max = 280.dp).gGlassCard(RoundedCornerShape(12.dp))
            .border(1.dp, colors.accent.copy(alpha = if (done) 0.15f else 0.35f), RoundedCornerShape(14.dp))
            .clickable(enabled = !done, onClick = onAccept).padding(start = 10.dp, end = 6.dp, top = 7.dp, bottom = 7.dp),
        verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        GIcon(if (done) "checkmark.circle" else icon, null, tint = if (done) GTone.Success.base else colors.accent, modifier = Modifier.size(20.dp))
        Column(Modifier.weight(1f, fill = false)) {
            Text(title, style = G.type.caption.copy(fontWeight = FontWeight.SemiBold), color = colors.textPrimary)
            Text(detail, style = G.type.caption2, color = colors.textSecondary, maxLines = 2, overflow = TextOverflow.Ellipsis)
            if (warning != null) Text("⚠︎ $warning", style = G.type.caption2, color = GTone.Warning.base, maxLines = 1)
        }
        if (done && undoTitle != null) GTextLink(undoTitle, onUndo, shape = RoundedCornerShape(8.dp), padding = PaddingValues(horizontal = 6.dp, vertical = 4.dp))
        else if (!done) GDiscButton("xmark", dismissTitle, onDismiss, size = 22.dp, ground = colors.track, small = true)
    }
}
