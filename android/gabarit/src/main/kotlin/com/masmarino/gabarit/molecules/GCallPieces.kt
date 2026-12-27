package com.masmarino.gabarit

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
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
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/** A call in a conversation, a capsule in its middle: its icon, what it was, how long; `action`: call back. `missed`: in red. */
@Composable
fun GCallLine(title: String, detail: String, icon: String, modifier: Modifier = Modifier, missed: Boolean = false, action: @Composable () -> Unit = {}) {
    val colors = G.colors
    Row(modifier.clip(CircleShape).background(colors.surface).border(1.dp, colors.hairline, CircleShape).padding(horizontal = 14.dp, vertical = 8.dp),
        verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
        GIcon(icon, null, tint = if (missed) colors.error else colors.textSecondary, modifier = Modifier.size(16.dp))
        Column {
            Text(title, style = G.type.caption.copy(fontWeight = FontWeight.SemiBold), color = if (missed) colors.error else colors.textPrimary)
            Text(detail, style = G.type.caption2, color = colors.textSecondary)
        }
        action()
    }
}

/** What goes on now and can be joined, a small green capsule. */
@Composable
fun GJoinButton(title: String, icon: String, modifier: Modifier = Modifier, clickLabel: String? = null, ground: Color = GPalette.patina600, onClick: () -> Unit) {
    Row(modifier.clip(CircleShape).background(ground).clickable(role = Role.Button, onClickLabel = clickLabel, onClick = onClick)
        .padding(horizontal = 10.dp, vertical = 5.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(5.dp)) {
        GIcon(icon, null, tint = Color.White, modifier = Modifier.size(14.dp))
        Text(title, color = Color.White, style = G.type.caption.copy(fontWeight = FontWeight.SemiBold))
    }
}

/** A brief word over a call's dark screen; without a `rim` and smaller, what goes wrong in it (`ground`: its colour). */
@Composable
fun GCallNotice(text: String, modifier: Modifier = Modifier, ground: Color = GPalette.graphite850, rim: Color? = GPalette.graphite700,
                style: TextStyle = G.type.callout, padding: PaddingValues = PaddingValues(horizontal = 16.dp, vertical = 8.dp)) {
    Text(text, style = style, color = GPalette.graphite100,
        modifier = modifier.clip(CircleShape).background(ground).then(if (rim == null) Modifier else Modifier.border(1.dp, rim, CircleShape)).padding(padding))
}

/** A call's large round button (answer, refuse, hang up), on its dark screen: its colour, its title under it. */
@Composable
fun GCallButton(icon: String, title: String, color: Color, modifier: Modifier = Modifier, size: Dp = 68.dp, onClick: () -> Unit) {
    Column(modifier, horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Box(Modifier.size(size).clip(CircleShape).background(color).clickable(role = Role.Button, onClickLabel = title, onClick = onClick),
            contentAlignment = Alignment.Center) {
            GIcon(icon, title, tint = Color.White, modifier = Modifier.size(size * 0.42f))
        }
        Text(title, style = G.type.caption, color = GPalette.graphite300)
    }
}

/** A call's switch (microphone, camera, loudspeaker), on its dark screen: light once on, dark otherwise; its title under it. */
@Composable
fun GCallToggle(icon: String, title: String, on: Boolean, modifier: Modifier = Modifier, onClick: () -> Unit) {
    Column(modifier, horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Box(Modifier.size(56.dp).clip(CircleShape).background(if (on) GPalette.graphite100 else GPalette.graphite700)
            .clickable(role = Role.Button, onClickLabel = title, onClick = onClick), contentAlignment = Alignment.Center) {
            GIcon(icon, title, tint = if (on) GPalette.graphite950 else GPalette.graphite100, modifier = Modifier.size(22.dp))
        }
        Text(title, style = G.type.caption2, color = GPalette.graphite300, maxLines = 1)
    }
}

/** A wide, low switch of a bar (microphone, sound): the ink once on, a trace of it otherwise, faded when it cannot be used. */
@Composable
fun GBarToggle(icon: String, title: String, on: Boolean, modifier: Modifier = Modifier, enabled: Boolean = true, description: String = title, onClick: () -> Unit) {
    Box(modifier.height(32.dp).clip(RoundedCornerShape(GRadius.md)).background(if (on) G.colors.ink else G.colors.ink.copy(alpha = 0.08f))
        .clickable(enabled = enabled, role = Role.Button, onClickLabel = title, onClick = onClick).semantics { contentDescription = description },
        contentAlignment = Alignment.Center) {
        GIcon(icon, null, tint = (if (on) G.backgroundOpaque else G.colors.ink).copy(alpha = if (enabled) 1f else 0.4f), modifier = Modifier.size(18.dp))
    }
}
