package com.masmarino.gabarit

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/** Someone in a call: their picture or video, a green ring while they speak. `ground`: what is behind (the call's grey if none). */
@Composable
fun GCallTile(speaking: Boolean, modifier: Modifier = Modifier, ratio: Float = 3f / 4f, ground: Modifier? = null, touch: Modifier = Modifier,
              content: @Composable BoxScope.() -> Unit) {
    val shape = RoundedCornerShape(GRadius.lg)
    Box(modifier.fillMaxWidth().aspectRatio(ratio).clip(shape).then(ground ?: Modifier.background(GPalette.graphite850))
        .border(if (speaking) 3.dp else 1.dp, if (speaking) GPalette.patina400 else GPalette.graphite700, shape).then(touch),
        contentAlignment = Alignment.Center, content = content)
}

/** A capsule on a call's picture: a name, whether the microphone is off. */
@Composable
fun GCallTag(modifier: Modifier = Modifier, padding: PaddingValues = PaddingValues(horizontal = 8.dp, vertical = 4.dp), content: @Composable RowScope.() -> Unit) {
    Row(modifier.background(GPalette.graphite950.copy(alpha = 0.75f), CircleShape).padding(padding),
        verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(5.dp), content = content)
}

/** A round button of a call's bar: light once `on`, red when it ends something, faded when it cannot be used. */
@Composable
fun GCallDisc(icon: String, title: String, on: Boolean, modifier: Modifier = Modifier, enabled: Boolean = true, danger: Boolean = false, onClick: () -> Unit) {
    Box(modifier.size(48.dp).clip(CircleShape).background(if (danger) GPalette.red600 else if (on) GPalette.graphite100 else GPalette.graphite850)
        .clickable(enabled = enabled, role = Role.Button, onClickLabel = title, onClick = onClick), contentAlignment = Alignment.Center) {
        GIcon(icon, title, tint = (if (danger) Color.White else if (on) GPalette.graphite950 else GPalette.graphite100).copy(alpha = if (enabled) 1f else 0.4f),
            modifier = Modifier.size(22.dp))
    }
}

/** One of several things to watch in a call (a shared screen): light once chosen. */
@Composable
fun GCallChip(title: String, icon: String, selected: Boolean, modifier: Modifier = Modifier, onClick: () -> Unit) {
    val color = if (selected) GPalette.graphite950 else GPalette.graphite100
    Row(modifier.clip(CircleShape).background(if (selected) GPalette.graphite100 else GPalette.graphite850).clickable(role = Role.Button, onClick = onClick)
        .padding(horizontal = 12.dp, vertical = 6.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
        GIcon(icon, null, tint = color, modifier = Modifier.size(14.dp))
        Text(title, style = G.type.caption.copy(fontWeight = FontWeight.SemiBold), color = color)
    }
}

/** A call's wide button (join, share): its colour, a spinner while it is `busy`. */
@Composable
fun GCallWideButton(title: String, icon: String, color: Color, modifier: Modifier = Modifier, height: Dp = 44.dp, style: TextStyle = G.type.callout,
                    busy: Boolean = false, onClick: () -> Unit) {
    Row(modifier.fillMaxWidth().height(height).clip(RoundedCornerShape(GRadius.md)).background(color.copy(alpha = if (busy) 0.6f else 1f))
        .clickable(enabled = !busy, role = Role.Button, onClick = onClick), horizontalArrangement = Arrangement.Center, verticalAlignment = Alignment.CenterVertically) {
        if (busy) GSpinner(size = 18.dp, color = Color.White)
        else {
            GIcon(icon, null, tint = Color.White, modifier = Modifier.size(18.dp))
            Spacer(Modifier.size(8.dp))
            Text(title, color = Color.White, style = style.copy(fontWeight = FontWeight.SemiBold))
        }
    }
}

/** The same as a capsule, the width of its words. */
@Composable
fun GCallCapsule(title: String, icon: String, color: Color, modifier: Modifier = Modifier, onClick: () -> Unit) {
    Row(modifier.clip(CircleShape).background(color).clickable(role = Role.Button, onClick = onClick).padding(horizontal = 16.dp, vertical = 9.dp),
        verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
        GIcon(icon, null, tint = Color.White, modifier = Modifier.size(16.dp))
        Text(title, style = G.type.callout.copy(fontWeight = FontWeight.SemiBold), color = Color.White)
    }
}

/** A small window over a call, as dark as it is. */
@Composable
fun GCallPanel(title: String, modifier: Modifier = Modifier, content: @Composable ColumnScope.() -> Unit) {
    val shape = RoundedCornerShape(GRadius.lg)
    Column(modifier.widthIn(max = 340.dp).clip(shape).background(GPalette.graphite900).border(1.dp, GPalette.graphite700, shape).padding(18.dp),
        verticalArrangement = Arrangement.spacedBy(14.dp)) {
        Text(title, style = G.type.headline, color = GPalette.graphite100)
        content()
    }
}

/** An option of a call, a row to switch, with a line under it. `enabled` false: faded, `detail` says why, in amber. */
@Composable
fun GCallOption(title: String, detail: String, icon: String, checked: Boolean, modifier: Modifier = Modifier, enabled: Boolean = true, onChange: (Boolean) -> Unit) {
    val alpha = if (enabled) 1f else 0.5f
    Column(modifier, verticalArrangement = Arrangement.spacedBy(4.dp)) {
        Row(Modifier.fillMaxWidth().toggleable(checked, enabled = enabled, role = Role.Switch, onValueChange = onChange),
            verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            GIcon(icon, null, tint = GPalette.graphite100.copy(alpha = alpha), modifier = Modifier.size(18.dp))
            Text(title, style = G.type.callout.copy(fontWeight = FontWeight.SemiBold), color = GPalette.graphite100.copy(alpha = alpha), modifier = Modifier.weight(1f))
            GSwitch(checked, Modifier.alpha(alpha))
        }
        Text(detail, style = G.type.caption, color = if (enabled) GPalette.graphite400 else GPalette.amber400)
    }
}

/** Something to know in a call, in its colour, until it is closed. */
@Composable
fun GCallBanner(text: String, icon: String, color: Color, closeTitle: String, onClose: () -> Unit, modifier: Modifier = Modifier) {
    val shape = RoundedCornerShape(GRadius.md)
    Row(modifier.fillMaxWidth().clip(shape).background(color.copy(alpha = 0.14f)).border(1.dp, color.copy(alpha = 0.4f), shape)
        .padding(horizontal = 12.dp, vertical = 10.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
        GIcon(icon, null, tint = color, modifier = Modifier.size(18.dp))
        Text(text, style = G.type.caption, color = GPalette.graphite100, modifier = Modifier.weight(1f))
        GDiscButton("xmark", closeTitle, onClose, size = 26.dp, inset = 4.dp, tint = GPalette.graphite300)
    }
}
