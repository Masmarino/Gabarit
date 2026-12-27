package com.masmarino.gabarit

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp

/** An event in a day's grid. `opaque`: it overlaps another one, which must not show through. */
@Composable
fun GEventBlock(title: String, color: Color, description: String, modifier: Modifier = Modifier, time: String? = null, opaque: Boolean = false,
                enabled: Boolean = true, onClick: () -> Unit) {
    val colors = G.colors
    val shape = RoundedCornerShape(6.dp)
    Row(modifier.clip(shape).then(if (opaque) Modifier.background(colors.background) else Modifier)) {
        Box(Modifier.width(3.dp).fillMaxHeight().background(color))
        Column(Modifier.weight(1f).fillMaxHeight().clip(shape).background(color.copy(alpha = 0.22f)).clickable(enabled = enabled, role = Role.Button, onClick = onClick)
            .semantics { contentDescription = description }.padding(start = 7.dp, end = 4.dp, top = 2.dp, bottom = 2.dp)) {
            Text(title, style = G.type.caption.copy(fontWeight = FontWeight.SemiBold), color = colors.textPrimary, maxLines = 1, overflow = TextOverflow.Ellipsis)
            if (time != null) Text(time, style = G.type.caption2, color = colors.textSecondary, maxLines = 1)
        }
    }
}

/** An event in a month's grid: one thin line. */
@Composable
fun GEventStrip(title: String, color: Color, modifier: Modifier = Modifier, enabled: Boolean = true, onClick: () -> Unit) {
    Row(modifier.fillMaxWidth().height(16.dp).clip(RoundedCornerShape(4.dp)).background(color.copy(alpha = 0.25f)).clickable(enabled = enabled, onClick = onClick)) {
        Box(Modifier.width(2.dp).fillMaxHeight().background(color))
        Text(title, Modifier.padding(horizontal = 3.dp), style = G.type.caption2, color = G.colors.textPrimary, maxLines = 1, overflow = TextOverflow.Ellipsis)
    }
}

/** An event in a list: its colour, its time, its title and its place. */
@Composable
fun GEventLine(title: String, time: String, color: Color, modifier: Modifier = Modifier, place: String? = null, enabled: Boolean = true, onClick: () -> Unit) {
    val colors = G.colors
    Row(modifier.fillMaxWidth().clip(RoundedCornerShape(GRadius.md)).clickable(enabled = enabled, onClick = onClick).padding(vertical = 4.dp),
        horizontalArrangement = Arrangement.spacedBy(12.dp), verticalAlignment = Alignment.CenterVertically) {
        GColorBar(color, Modifier.height(36.dp), 4.dp)
        Text(time, style = G.type.footnote, color = colors.textSecondary, modifier = Modifier.width(96.dp))
        Column(Modifier.weight(1f)) {
            Text(title, style = G.type.callout, color = colors.textPrimary, maxLines = 1, overflow = TextOverflow.Ellipsis)
            if (place != null) Text(place, style = G.type.caption2, color = colors.textSecondary, maxLines = 1, overflow = TextOverflow.Ellipsis)
        }
    }
}

/** The time it is, across a day's grid: a red line, its dot on the day itself (`here`), faint on the others. */
@Composable
fun GNowLine(here: Boolean, modifier: Modifier = Modifier) {
    val color = G.colors.error
    Row(modifier.fillMaxWidth().height(8.dp), verticalAlignment = Alignment.CenterVertically) {
        if (here) Box(Modifier.size(8.dp).background(color, CircleShape))
        Box(Modifier.weight(1f).height(1.5.dp).background(color.copy(alpha = if (here) 1f else 0.3f)))
    }
}

/** A day above its column: its name, its number (in a disc when it is today). */
@Composable
fun GDayHeading(name: String, number: String, today: Boolean, modifier: Modifier = Modifier, enabled: Boolean = true, onClick: () -> Unit) {
    Column(modifier.clickable(enabled = enabled, onClick = onClick).padding(top = 6.dp), horizontalAlignment = Alignment.CenterHorizontally) {
        Text(name, style = G.type.caption2, color = G.colors.textDiscret, maxLines = 1)
        GDayDisc(number, today, 30.dp, G.type.title3.copy(fontWeight = FontWeight.SemiBold))
    }
}

/** A day to choose in a strip: its letter, its number in a disc once chosen. */
@Composable
fun GDayPick(letter: String, number: String, selected: Boolean, modifier: Modifier = Modifier, onClick: () -> Unit) {
    Column(modifier.clip(RoundedCornerShape(10.dp)).clickable(role = Role.Button, onClick = onClick).padding(vertical = 4.dp),
        horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(6.dp)) {
        Text(letter, style = G.type.caption2.copy(fontWeight = FontWeight.SemiBold), color = G.colors.textSecondary)
        GDayDisc(number, selected, 30.dp, G.type.callout.copy(fontWeight = if (selected) FontWeight.Bold else FontWeight.Medium), markedColor = Color.White)
    }
}
