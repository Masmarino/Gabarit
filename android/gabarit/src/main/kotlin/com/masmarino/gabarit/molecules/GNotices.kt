package com.masmarino.gabarit

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBarsPadding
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
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/** A notice at the head of a page: a strong line on a grey card, then what can be done. */
@Composable
fun GNoticeCard(title: String, modifier: Modifier = Modifier, actions: @Composable () -> Unit = {}) {
    Column(modifier.fillMaxWidth().background(G.colors.track, RoundedCornerShape(GRadius.lg)).padding(12.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Text(title, style = G.type.callout.copy(fontWeight = FontWeight.SemiBold), color = G.colors.textPrimary)
        actions()
    }
}

/** An invitation or a welcome, a card tinted with the accent: its icon, its title, a cross (`onClose`), then what it says. */
@Composable
fun GInviteCard(modifier: Modifier = Modifier, gap: Dp = 8.dp, content: @Composable ColumnScope.() -> Unit) {
    Column(modifier.fillMaxWidth().gGlassCard(RoundedCornerShape(GRadius.lg), tint = G.colors.accent).padding(14.dp),
        verticalArrangement = Arrangement.spacedBy(gap), content = content)
}

/** The first line of a `GInviteCard`. */
@Composable
fun GInviteTitle(title: String, icon: String, modifier: Modifier = Modifier, iconSize: Dp = 20.dp, gap: Dp = 8.dp, closeTitle: String = "", onClose: (() -> Unit)? = null) {
    val colors = G.colors
    Row(modifier, verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(gap)) {
        GIcon(icon, null, tint = colors.accent, modifier = Modifier.size(iconSize))
        Text(title, style = G.type.headline, color = colors.textPrimary, modifier = if (onClose != null) Modifier.weight(1f) else Modifier)
        if (onClose != null) GDiscButton("xmark", closeTitle, onClose, size = 26.dp, inset = 4.dp)
    }
}

/** A line that leads somewhere, inside a card: an icon and a few strong words in the accent. */
@Composable
fun GActionLine(title: String, icon: String, modifier: Modifier = Modifier, onClick: () -> Unit) {
    val colors = G.colors
    Row(modifier.fillMaxWidth().clip(RoundedCornerShape(GRadius.md)).clickable(role = Role.Button, onClick = onClick).padding(vertical = 4.dp),
        verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        GIcon(icon, null, tint = colors.accentText, modifier = Modifier.size(18.dp))
        Text(title, style = G.type.callout.copy(fontWeight = FontWeight.SemiBold), color = colors.accentText)
    }
}

/** A quiet line above a field (a rhythm, a limit): a small icon and a few words, in one colour. */
@Composable
fun GStatusLine(text: String, icon: String, modifier: Modifier = Modifier, color: Color = G.colors.textDiscret) {
    Row(modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
        GIcon(icon, null, tint = color, modifier = Modifier.size(14.dp))
        Text(text, style = G.type.caption, color = color)
    }
}

/** What an offer opens, and a button to it: an icon in `tint` (a padlock), a strong line, a quiet one. */
@Composable
fun GOfferCard(title: String, detail: String, icon: String, tint: Color, actionTitle: String, modifier: Modifier = Modifier, onAction: () -> Unit) {
    val colors = G.colors
    Row(modifier.fillMaxWidth().clip(RoundedCornerShape(GRadius.md)).background(colors.surface).padding(horizontal = 14.dp, vertical = 10.dp),
        verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp)) {
        GIcon(icon, null, tint = tint, modifier = Modifier.size(18.dp))
        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
            Text(title, style = G.type.callout.copy(fontWeight = FontWeight.SemiBold), color = colors.textPrimary)
            Text(detail, style = G.type.caption, color = colors.textSecondary)
        }
        GButton(actionTitle, onAction, variant = GButtonVariant.Primary)
    }
}

/** The same offer in one quiet row, at the foot of a picker: an icon in `tint`, a line, a chevron. */
@Composable
fun GOfferRow(text: String, icon: String, tint: Color, modifier: Modifier = Modifier, clickLabel: String? = null, onClick: () -> Unit) {
    Row(modifier.fillMaxWidth().clip(RoundedCornerShape(GRadius.md)).clickable(role = Role.Button, onClickLabel = clickLabel, onClick = onClick)
        .padding(horizontal = 12.dp, vertical = 10.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
        GIcon(icon, null, tint = tint, modifier = Modifier.size(16.dp))
        Text(text, style = G.type.caption, color = G.colors.textSecondary, modifier = Modifier.weight(1f))
        GIcon("chevron.right", null, tint = G.colors.textDiscret, modifier = Modifier.size(12.dp))
    }
}

/** What changed and is not saved yet, on liquid glass at the foot of a page: undo it all, or save. */
@Composable
fun GUnsavedBar(title: String, resetTitle: String, saveTitle: String, onReset: () -> Unit, onSave: () -> Unit, modifier: Modifier = Modifier,
                busy: Boolean = false, canSave: Boolean = true, backdrop: GBackdrop? = null) {
    val shape = RoundedCornerShape(GRadius.lg)
    val colors = G.colors
    Row(modifier.fillMaxWidth().padding(horizontal = 12.dp, vertical = 10.dp).navigationBarsPadding().gLiquidGlass(shape, backdrop).clip(shape)
        .padding(start = 14.dp, end = 8.dp, top = 8.dp, bottom = 8.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
        GIcon("exclamationmark.circle", null, tint = GPalette.amber400, modifier = Modifier.size(18.dp))
        Text(title, style = G.type.callout.copy(fontWeight = FontWeight.SemiBold), color = colors.ink, modifier = Modifier.weight(1f), maxLines = 2)
        GTextLink(resetTitle, onReset, style = G.type.callout, color = colors.ink2, padding = PaddingValues(horizontal = 6.dp, vertical = 8.dp), enabled = !busy)
        GTextLink(saveTitle, onSave, style = G.type.callout.copy(fontWeight = FontWeight.SemiBold), color = G.onAccent, padding = PaddingValues(horizontal = 14.dp, vertical = 8.dp),
            enabled = canSave && !busy, ground = if (canSave) colors.accent else colors.ink3)
    }
}
