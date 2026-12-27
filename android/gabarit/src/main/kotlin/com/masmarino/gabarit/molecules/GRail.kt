package com.masmarino.gabarit

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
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
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/** A page of a tablet's rail: its icon above its name, on a wash of the accent once chosen; how many things wait in it. */
@Composable
fun GRailTab(title: String, icon: String, selected: Boolean, modifier: Modifier = Modifier, count: Int = 0, onClick: () -> Unit) {
    val colors = G.colors
    val shape = RoundedCornerShape(14.dp)
    Box(modifier.fillMaxWidth().clip(shape)
        .then(if (selected) Modifier.background(colors.accent.copy(alpha = 0.14f)).border(1.dp, colors.accent.copy(alpha = 0.35f), shape) else Modifier)
        .clickable(role = Role.Tab, onClick = onClick).semantics { this.selected = selected }.padding(vertical = 8.dp)) {
        Column(Modifier.fillMaxWidth(), horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(3.dp)) {
            GIcon(icon, null, tint = if (selected) colors.accentText else colors.textSecondary, modifier = Modifier.size(22.dp))
            Text(title, style = G.type.caption2.copy(fontWeight = FontWeight.SemiBold),
                color = if (selected) colors.textPrimary else colors.textSecondary, maxLines = 1, overflow = TextOverflow.Ellipsis)
        }
        if (count > 0) Text("$count", style = G.type.caption2.copy(fontWeight = FontWeight.Bold), color = G.onAccent,
            modifier = Modifier.align(Alignment.TopEnd).padding(end = 10.dp).clip(RoundedCornerShape(50)).background(colors.accent).padding(horizontal = 5.dp))
    }
}

/** A place in a row of them, a square of its picture (`content`): ringed with the accent once chosen, how many things wait in it. */
@Composable
fun GDockTile(name: String, selected: Boolean, modifier: Modifier = Modifier, count: Int = 0, onClick: () -> Unit, content: @Composable () -> Unit) {
    val colors = G.colors
    val shape = RoundedCornerShape(12.dp)
    Box(modifier.size(46.dp).clip(shape).border(if (selected) 2.dp else 1.dp, if (selected) colors.accent else colors.track, shape)
        .clickable(role = Role.Tab, onClickLabel = name, onClick = onClick)
        .semantics { this.selected = selected; contentDescription = name }, contentAlignment = Alignment.Center) {
        content()
        if (count > 0) Text("$count", style = G.type.caption2.copy(fontWeight = FontWeight.Bold), color = G.onAccent,
            modifier = Modifier.align(Alignment.TopEnd).clip(RoundedCornerShape(50)).background(colors.accent).padding(horizontal = 4.dp))
    }
}

/** A line of a tablet's side column (a folder, a label): an icon or `leading`, its name, a count; `level`: how deep it is. */
@Composable
fun GSidebarLine(title: String, icon: String?, selected: Boolean, modifier: Modifier = Modifier, count: Int? = null, level: Int = 0,
                 leading: (@Composable () -> Unit)? = null, onClick: () -> Unit) {
    val colors = G.colors
    Row(modifier.fillMaxWidth().clip(RoundedCornerShape(10.dp)).then(if (selected) Modifier.background(colors.accent.copy(alpha = 0.14f)) else Modifier)
        .clickable(role = Role.Tab, onClick = onClick).semantics { this.selected = selected }
        .padding(start = (10 + level * 14).dp, end = 10.dp, top = 9.dp, bottom = 9.dp),
        horizontalArrangement = Arrangement.spacedBy(10.dp), verticalAlignment = Alignment.CenterVertically) {
        if (icon != null) GIcon(icon, null, tint = if (selected) colors.accentText else colors.textSecondary, modifier = Modifier.size(18.dp))
        leading?.invoke()
        Text(title, style = G.type.callout, color = colors.textPrimary, maxLines = 1, overflow = TextOverflow.Ellipsis, modifier = Modifier.weight(1f))
        if (count != null) Text("$count", style = G.type.caption, color = colors.textSecondary)
    }
}

/** A place of a narrow rail beside a page (its sections): what stands for it, on a trace of the accent while it is in view. */
@Composable
fun GRailMark(name: String, selected: Boolean, modifier: Modifier = Modifier, onClick: () -> Unit, content: @Composable () -> Unit) {
    Box(modifier.size(40.dp).clip(RoundedCornerShape(GRadius.sm)).background(if (selected) G.colors.accent.copy(alpha = 0.16f) else Color.Transparent)
        .clickable(role = Role.Tab, onClickLabel = name, onClick = onClick)
        .clearAndSetSemantics { contentDescription = name; this.selected = selected }, contentAlignment = Alignment.Center) { content() }
}

/** The button at the end of a rail, the size of its tiles, on liquid glass. */
@Composable
fun GRailButton(icon: String, title: String, modifier: Modifier = Modifier, backdrop: GBackdrop? = null, onClick: () -> Unit) {
    val shape = RoundedCornerShape(GRailTileMetrics.radius)
    Box(modifier.size(GRailTileMetrics.size).gLiquidGlass(shape, backdrop).clip(shape).clickable(role = Role.Button, onClickLabel = title, onClick = onClick),
        contentAlignment = Alignment.Center) { GIcon(icon, title, tint = G.colors.ink, modifier = Modifier.size(22.dp)) }
}

/** A closed folder of a rail: up to four of what it holds, two by two, on its colour. `item`: draws one at the size and radius given. */
@Composable
fun GFolderPreview(count: Int, color: Color, modifier: Modifier = Modifier, item: @Composable (index: Int, size: Dp, radius: Dp) -> Unit) {
    BoxWithConstraints(modifier.fillMaxSize().background(color.copy(alpha = 0.3f)).background(Color.White.copy(alpha = 0.06f)), contentAlignment = Alignment.Center) {
        val scale = maxWidth / GRailTileMetrics.size
        val gap = 4.dp * scale
        val small = (maxWidth - 10.dp * scale - gap) / 2
        Column(verticalArrangement = Arrangement.spacedBy(gap)) {
            (0 until count.coerceAtMost(4)).chunked(2).forEach { line ->
                Row(horizontalArrangement = Arrangement.spacedBy(gap)) { line.forEach { item(it, small, GRailTileMetrics.radius(small)) } }
            }
        }
    }
}
