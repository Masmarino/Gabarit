package com.masmarino.gabarit

import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.clickable
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp

/** A card that opens something. `plain`: without its glass; `tint`: what it is about is running. */
@Composable
fun GCardRow(onClick: () -> Unit, modifier: Modifier = Modifier, plain: Boolean = false, tint: Color? = null, content: @Composable RowScope.() -> Unit) {
    val shape = RoundedCornerShape(GRadius.lg)
    Row(modifier.fillMaxWidth().then(if (plain) Modifier.clip(shape) else Modifier.gGlassCard(shape, tint = tint))
        .clickable(role = Role.Button, onClick = onClick).padding(14.dp),
        horizontalArrangement = Arrangement.spacedBy(14.dp), verticalAlignment = Alignment.CenterVertically) {
        content()
        GIcon("chevron.right", null, tint = G.colors.textDiscret)
    }
}

/** A numbered line of a text (a rule, a step): the number in its disc, or the line alone. */
@Composable
fun GNumberedLine(number: String?, text: String, modifier: Modifier = Modifier) {
    Row(modifier, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
        if (number != null) GNumberDisc(number)
        Text(text, style = G.type.body, color = G.colors.textPrimary, modifier = Modifier.weight(1f))
    }
}

/** A glass with its title and a way to all of it ("See all") above what it holds; `detail`: a quiet word after the title. */
@Composable
fun GTitledGlass(title: String, actionTitle: String, onAction: () -> Unit, modifier: Modifier = Modifier, detail: String? = null, content: @Composable () -> Unit) {
    val colors = G.colors
    GGlass(modifier.fillMaxWidth()) {
        Row(Modifier.fillMaxWidth().padding(start = 16.dp, end = 8.dp, top = 12.dp), verticalAlignment = Alignment.CenterVertically) {
            Text(title, style = G.type.headline, color = colors.ink, modifier = Modifier.semantics { heading() })
            if (detail != null) Text("  $detail", style = G.type.footnote, color = colors.ink2)
            Spacer(Modifier.weight(1f))
            Row(Modifier.clip(RoundedCornerShape(6.dp)).clickable(role = Role.Button, onClick = onAction).padding(4.dp),
                verticalAlignment = Alignment.CenterVertically) {
                Text(actionTitle, style = G.type.footnote.copy(fontWeight = FontWeight.SemiBold), color = colors.accentText)
                GIcon("chevron.right", null, tint = colors.accentText, modifier = Modifier.size(16.dp))
            }
        }
        content()
    }
}

/** A document, a card tinted with the accent: its icon, its name, a line on it; `mark`: a small icon at the end. */
@OptIn(ExperimentalFoundationApi::class)
@Composable
fun GDocumentCard(title: String, detail: String, icon: String, onClick: () -> Unit, modifier: Modifier = Modifier, mark: String? = null,
                  markDescription: String? = null, onLongClick: (() -> Unit)? = null, longClickLabel: String? = null) {
    val colors = G.colors
    Row(modifier.fillMaxWidth().gGlassCard(RoundedCornerShape(GRadius.md), tint = colors.accent)
        .combinedClickable(onLongClick = onLongClick, onLongClickLabel = longClickLabel, onClick = onClick).padding(horizontal = 14.dp, vertical = 10.dp),
        horizontalArrangement = Arrangement.spacedBy(12.dp), verticalAlignment = Alignment.CenterVertically) {
        GIcon(icon, null, tint = colors.accent, modifier = Modifier.size(26.dp))
        Column(Modifier.weight(1f)) {
            Text(title, style = G.type.body, color = colors.textPrimary, maxLines = 1)
            if (detail.isNotEmpty()) Text(detail, style = G.type.caption, color = colors.textSecondary)
        }
        if (mark != null) GIcon(mark, markDescription, tint = colors.textDiscret, modifier = Modifier.size(16.dp))
    }
}
