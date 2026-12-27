package com.masmarino.gabarit

import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp

/** A note in a grid. `edge`, `ground`: its own colour; `selected`: null outside a selection. */
@OptIn(ExperimentalFoundationApi::class)
@Composable
fun GNoteCard(title: String, preview: String, labels: List<String>, date: String, onClick: () -> Unit, onLongClick: () -> Unit, modifier: Modifier = Modifier,
              previewLines: Int = 4, tint: Color? = null, edge: Color? = null, ground: Color? = null, selected: Boolean? = null,
              marks: @Composable RowScope.() -> Unit = {}) {
    val colors = G.colors
    val shape = RoundedCornerShape(14.dp)
    Column(
        modifier.fillMaxWidth().heightIn(min = 100.dp).gGlassCard(shape, tint = tint).clip(shape)
            .then(if (edge != null) Modifier.background(ground ?: Color.Transparent).drawBehind { drawRect(edge, size = Size(4.dp.toPx(), size.height)) } else Modifier)
            .then(if (selected == true) Modifier.border(2.dp, colors.accent, shape) else Modifier)
            .combinedClickable(role = Role.Button, onClick = onClick, onLongClick = onLongClick)
            .then(if (selected != null) Modifier.semantics { this.selected = selected } else Modifier)
            .padding(start = if (edge != null) 16.dp else 12.dp, end = 12.dp, top = 12.dp, bottom = 12.dp),
        verticalArrangement = Arrangement.spacedBy(6.dp),
    ) {
        if (title.isNotEmpty()) Text(title, style = G.type.callout.copy(fontWeight = FontWeight.SemiBold), color = colors.textPrimary, maxLines = 2, overflow = TextOverflow.Ellipsis)
        if (preview.isNotBlank()) Text(preview, style = G.type.footnote, color = colors.textSecondary, maxLines = previewLines, overflow = TextOverflow.Ellipsis)
        if (labels.isNotEmpty()) Row(horizontalArrangement = Arrangement.spacedBy(4.dp)) {
            labels.forEach { label ->
                Text(label, style = G.type.caption2, color = colors.accentText, maxLines = 1, overflow = TextOverflow.Ellipsis,
                    modifier = Modifier.weight(1f, fill = false).background(colors.accent.copy(alpha = 0.14f), CircleShape).padding(horizontal = 6.dp, vertical = 2.dp))
            }
        }
        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(4.dp)) {
            Text(date, style = G.type.caption2, color = colors.textDiscret, modifier = Modifier.weight(1f))
            marks()
        }
    }
}
