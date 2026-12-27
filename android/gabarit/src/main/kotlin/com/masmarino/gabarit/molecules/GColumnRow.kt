package com.masmarino.gabarit

import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.background
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.ReadOnlyComposable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

private val gColumnSelection: Color
    @Composable @ReadOnlyComposable get() = if (G.isDark) GPalette.rust400.copy(alpha = 0.16f) else GPalette.rust500.copy(alpha = 0.10f)

@Composable
private fun GUnreadMark(modifier: Modifier = Modifier, width: Dp = 4.dp) {
    Box(modifier.size(width, 10.dp).background(G.colors.textPrimary, RoundedCornerShape(2.dp)))
}

/** A row of a column (a channel): its icon or what is in `leading`, its name, a line under it; `unread`: stronger, marked on its edge. */
@OptIn(ExperimentalFoundationApi::class)
@Composable
fun GColumnRow(name: String, selected: Boolean, unread: Boolean, onClick: () -> Unit, modifier: Modifier = Modifier, icon: String? = null, detail: String? = null,
               onLongClick: (() -> Unit)? = null, longClickLabel: String? = null, leading: @Composable () -> Unit = {}, trailing: @Composable RowScope.() -> Unit = {}) {
    val colors = G.colors
    Box(modifier.fillMaxWidth()) {
        Row(Modifier.fillMaxWidth().heightIn(min = 40.dp).clip(RoundedCornerShape(GRadius.md)).background(if (selected) gColumnSelection else Color.Transparent)
            .semantics { this.selected = selected }
            .combinedClickable(role = Role.Button, onLongClick = onLongClick, onLongClickLabel = longClickLabel, onClick = onClick)
            .padding(horizontal = 12.dp, vertical = 2.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
            Box(Modifier.size(22.dp), contentAlignment = Alignment.Center) {
                if (icon != null) GIcon(icon, null, tint = if (selected) colors.accent else colors.textDiscret, modifier = Modifier.size(20.dp)) else leading()
            }
            Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(1.dp)) {
                Text(name, style = G.type.body.copy(fontWeight = if (selected || unread) FontWeight.SemiBold else FontWeight.Normal),
                    color = if (selected) colors.accentText else if (unread) colors.textPrimary else colors.textSecondary, maxLines = 1, overflow = TextOverflow.Ellipsis)
                if (!detail.isNullOrEmpty()) Text(detail, style = G.type.footnote, color = colors.textDiscret, maxLines = 1, overflow = TextOverflow.Ellipsis)
            }
            trailing()
        }
        if (unread && !selected) GUnreadMark(Modifier.align(Alignment.CenterStart).offset(x = (-6).dp))
    }
}

/** The measures of a row on glass, and of what lines up with it. */
object GGlassRowMetrics {
    val height = 38.dp
    val touch = GControlMetrics.touchTarget
    val radius = 9.dp
    val margin = 8.dp
}

/** The same row on a glass panel: chosen, a thicker glass; `quiet`: greyed (muted). */
@OptIn(ExperimentalFoundationApi::class)
@Composable
fun GGlassRow(name: String, icon: String, selected: Boolean, unread: Boolean, onClick: () -> Unit, modifier: Modifier = Modifier, quiet: Boolean = false,
              onLongClick: (() -> Unit)? = null, longClickLabel: String? = null, trailing: @Composable RowScope.() -> Unit = {}) {
    val colors = G.colors
    val strong = selected || unread
    val shape = RoundedCornerShape(GGlassRowMetrics.radius)
    Box(modifier.fillMaxWidth().height(GGlassRowMetrics.touch).semantics { this.selected = selected }
        .combinedClickable(role = Role.Button, onLongClick = onLongClick, onLongClickLabel = longClickLabel, onClick = onClick), contentAlignment = Alignment.Center) {
        Row(Modifier.fillMaxWidth().height(GGlassRowMetrics.height)
            .gSelectedOnGlass(selected, shape)
            .alpha(if (quiet && !selected) 0.55f else 1f).padding(horizontal = GGlassRowMetrics.margin),
            verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            Box(Modifier.size(20.dp), contentAlignment = Alignment.Center) {
                GIcon(icon, null, tint = if (selected) colors.accent else if (unread) colors.textPrimary else colors.textSecondary, modifier = Modifier.size(16.dp))
            }
            Text(name, style = G.type.body.copy(fontWeight = if (strong) FontWeight.SemiBold else FontWeight.Normal),
                color = if (strong) colors.textPrimary else colors.textSecondary, maxLines = 1, overflow = TextOverflow.Ellipsis, modifier = Modifier.weight(1f))
            trailing()
        }
    }
}

/** The frame of a conversation's row in a column: `leading` (the photo), what is said of it, `trailing`. `onGlass`: on a glass panel. */
@OptIn(ExperimentalFoundationApi::class)
@Composable
fun GConversationRow(selected: Boolean, unread: Boolean, onClick: () -> Unit, modifier: Modifier = Modifier, onGlass: Boolean = false, onLongClick: (() -> Unit)? = null,
                     longClickLabel: String? = null, leading: @Composable () -> Unit, trailing: @Composable RowScope.() -> Unit = {}, content: @Composable ColumnScope.() -> Unit) {
    val shape = RoundedCornerShape(GRadius.lg)
    Box(modifier.fillMaxWidth().padding(horizontal = 10.dp, vertical = 2.dp)) {
        Box(Modifier.fillMaxWidth().gSelectedOnGlass(selected && onGlass, shape).clip(shape)
            .background(if (selected && !onGlass) gColumnSelection else Color.Transparent)) {
            Row(Modifier.fillMaxWidth().heightIn(min = 56.dp).semantics { this.selected = selected }
                .combinedClickable(role = Role.Button, onLongClick = onLongClick, onLongClickLabel = longClickLabel, onClick = onClick)
                .padding(start = 8.dp, end = 10.dp, top = 6.dp, bottom = 6.dp),
                verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                leading()
                Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(1.dp), content = content)
                trailing()
            }
        }
        if (unread && !selected && !onGlass) GUnreadMark(Modifier.align(Alignment.CenterStart).offset(x = (-7).dp), 3.dp)
    }
}

/** A pinned conversation: its photo in large, `mark` on its corner (what was not read), its title; `quietTitle`: muted, and said so. */
@OptIn(ExperimentalFoundationApi::class)
@Composable
fun GPinnedTile(title: String, unread: Boolean, onClick: () -> Unit, modifier: Modifier = Modifier, quietTitle: String? = null, onLongClick: (() -> Unit)? = null,
                mark: @Composable BoxScope.() -> Unit = {}, photo: @Composable () -> Unit) {
    val colors = G.colors
    Column(modifier.fillMaxWidth().combinedClickable(role = Role.Button, onLongClick = onLongClick, onClick = onClick),
        horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(6.dp)) {
        Box(Modifier.size(76.dp), contentAlignment = Alignment.Center) {
            photo()
            mark()
        }
        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(3.dp)) {
            if (quietTitle != null) GIcon("bell.slash", quietTitle, tint = colors.textDiscret, modifier = Modifier.size(12.dp))
            Text(title, maxLines = 1, overflow = TextOverflow.Ellipsis, style = G.type.caption.copy(fontWeight = if (unread) FontWeight.Bold else FontWeight.Medium),
                color = colors.textPrimary)
        }
    }
}
