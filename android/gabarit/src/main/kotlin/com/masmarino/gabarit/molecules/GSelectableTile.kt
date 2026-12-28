package com.masmarino.gabarit

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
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
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/** A drawing to choose and its name under it: a ring of the accent once chosen. `ratio`: the drawing's width over its height. */
@Composable
fun GSelectableTile(title: String, selected: Boolean, modifier: Modifier = Modifier, ratio: Float = 1f, onClick: () -> Unit, content: @Composable () -> Unit) {
    val colors = G.colors
    val shape = RoundedCornerShape(14.dp)
    Column(modifier.fillMaxWidth().semantics { this.selected = selected }.clickable(role = Role.RadioButton, onClick = onClick),
        horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(6.dp)) {
        Box(Modifier.fillMaxWidth().aspectRatio(ratio).clip(shape).border(if (selected) 2.5.dp else 1.dp, if (selected) colors.accent else colors.hairline, shape),
            contentAlignment = Alignment.Center) { content() }
        Text(title, style = G.type.caption, color = if (selected) colors.textPrimary else colors.textSecondary, maxLines = 1, overflow = TextOverflow.Ellipsis)
    }
}

/** A choice in words, in its own `style` (a font, an effect): a soft ground, a ring of the accent once chosen. */
@Composable
fun GSelectableLabel(title: String, selected: Boolean, modifier: Modifier = Modifier, style: TextStyle = G.type.callout, onClick: () -> Unit) {
    val colors = G.colors
    val shape = RoundedCornerShape(12.dp)
    Box(modifier.fillMaxWidth().height(48.dp).clip(shape).background(if (selected) colors.accent.copy(alpha = 0.1f) else colors.track.faded(0.5f))
        .border(if (selected) 2.5.dp else 1.dp, if (selected) colors.accent else colors.hairline, shape)
        .semantics { this.selected = selected }.clickable(role = Role.RadioButton, onClick = onClick), contentAlignment = Alignment.Center) {
        Text(title, style = style, color = if (selected) colors.textPrimary else colors.textSecondary, maxLines = 1)
    }
}

/** A small square to choose, its `ground` its own (a colour, a gradient): a ring away from it and a tick on the corner of the ring once chosen. `locked`: a padlock instead. */
@Composable
fun GSelectableSwatch(name: String, selected: Boolean, ground: Modifier, modifier: Modifier = Modifier, framed: Boolean = false, side: Dp = 56.dp,
                      locked: Boolean = false, onClick: () -> Unit, content: @Composable () -> Unit = {}) {
    val colors = G.colors
    val shape = RoundedCornerShape(10.dp)
    val ring = RoundedCornerShape(14.dp)
    Box(modifier.size(side + 6.dp), contentAlignment = Alignment.Center) {
        Box(Modifier.matchParentSize().semantics { this.selected = selected; contentDescription = name }.then(if (selected) Modifier.border(2.dp, colors.accent, ring) else Modifier)
            .clip(ring).clickable(role = Role.RadioButton, onClick = onClick))
        Box(Modifier.size(if (selected) side - 2.dp else side).clip(shape).then(ground)
            .then(if (framed || !selected) Modifier.border(1.dp, colors.hairline, shape) else Modifier)) {
            content()
            if (locked) GLockedVeil()
        }
        if (selected && !locked) Box(Modifier.align(Alignment.TopEnd).offset(6.dp, (-6).dp).size(20.dp)
            .background(colors.accent, CircleShape), contentAlignment = Alignment.Center) {
            GIcon("checkmark", null, tint = G.onAccent, modifier = Modifier.size(12.dp))
        }
    }
}

/** Over a drawing that cannot be chosen yet: a veil and a padlock. */
@Composable
fun GLockedVeil(modifier: Modifier = Modifier) {
    Box(modifier.fillMaxSize().background(Color.Black.copy(alpha = 0.32f)), contentAlignment = Alignment.Center) {
        GIcon("lock.fill", null, tint = Color.White, modifier = Modifier.size(16.dp))
    }
}

/** "None" in a grid of drawings. */
@Composable
fun GNoneTile() {
    Box(Modifier.fillMaxSize().background(G.colors.track.faded(0.5f)), contentAlignment = Alignment.Center) { GNoneSymbol() }
}

/** An icon to choose among others (a folder's), in the colour it goes with: full once chosen, a trace of it otherwise. */
@Composable
fun GIconChoice(icon: String, title: String, selected: Boolean, tint: Color, modifier: Modifier = Modifier, onClick: () -> Unit) {
    Box(modifier.size(38.dp).clip(RoundedCornerShape(GRadius.md)).background(if (selected) tint else tint.copy(alpha = 0.16f))
        .clickable(role = Role.RadioButton, onClickLabel = title, onClick = onClick).semantics { this.selected = selected; contentDescription = title },
        contentAlignment = Alignment.Center) {
        GIcon(icon, null, tint = if (selected) Color.White else tint, modifier = Modifier.size(18.dp))
    }
}
