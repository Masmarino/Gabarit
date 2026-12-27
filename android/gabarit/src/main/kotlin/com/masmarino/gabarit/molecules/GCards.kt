package com.masmarino.gabarit

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/** The head of a place: its banner, its icon across the banner's edge, its name, a line on it, its state after a green dot. */
@Composable
fun GBannerHeader(name: String, state: String, modifier: Modifier = Modifier, detail: String = "", icon: @Composable () -> Unit, banner: @Composable BoxScope.() -> Unit) {
    val colors = G.colors
    Column(modifier.fillMaxWidth().gGlassCard(RoundedCornerShape(GRadius.lg))) {
        Box(Modifier.fillMaxWidth().aspectRatio(3f)) {
            banner()
            Box(Modifier.align(Alignment.BottomStart).offset(x = 14.dp, y = 22.dp).background(colors.surface, RoundedCornerShape(GRadius.md)).padding(3.dp)) { icon() }
        }
        Column(Modifier.padding(start = 14.dp, end = 14.dp, top = 28.dp, bottom = 14.dp), verticalArrangement = Arrangement.spacedBy(2.dp)) {
            Text(name, style = G.type.title3, color = colors.textPrimary, maxLines = 2, overflow = TextOverflow.Ellipsis)
            if (detail.isNotBlank()) Text(detail, style = G.type.callout, color = colors.textSecondary, maxLines = 2, overflow = TextOverflow.Ellipsis)
            Row(Modifier.padding(top = 2.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                GDot(colors.success, size = 7.dp)
                Text(state, style = G.type.caption, color = colors.textDiscret)
            }
        }
    }
}

/** A tile that does something at once (play a sound): its picture, its name. */
@Composable
fun GActionTile(name: String, clickLabel: String, modifier: Modifier = Modifier, onClick: () -> Unit, picture: @Composable () -> Unit) {
    Column(modifier.fillMaxWidth().aspectRatio(1.35f).gGlassCard(RoundedCornerShape(GRadius.lg))
        .clickable(role = Role.Button, onClickLabel = clickLabel, onClick = onClick).padding(8.dp),
        horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(4.dp, Alignment.CenterVertically)) {
        picture()
        Text(name, style = G.type.caption.copy(fontWeight = FontWeight.SemiBold), color = G.colors.textPrimary, maxLines = 2, overflow = TextOverflow.Ellipsis,
            textAlign = TextAlign.Center)
    }
}

/** What a list holds, in a line or two, that opens it. `plain`: laid on a glass that is already there. */
@Composable
fun GSummaryRow(title: String, detail: String, icon: String, onClick: () -> Unit, modifier: Modifier = Modifier, plain: Boolean = false, detailLines: Int = 2) {
    val colors = G.colors
    Row(modifier.fillMaxWidth().then(if (plain) Modifier else Modifier.gGlassCard(RoundedCornerShape(GRadius.lg)))
        .clickable(role = Role.Button, onClick = onClick).padding(16.dp),
        horizontalArrangement = Arrangement.spacedBy(12.dp), verticalAlignment = Alignment.CenterVertically) {
        GIcon(icon, null, tint = colors.accent, modifier = Modifier.size(24.dp))
        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
            Text(title, style = G.type.body.copy(fontWeight = FontWeight.SemiBold), color = colors.textPrimary)
            Text(detail, style = G.type.footnote, color = colors.textSecondary, maxLines = detailLines)
        }
        GIcon("chevron.right", null, tint = colors.textDiscret)
    }
}

/** A panel with a line of controls at its foot, always in view. It takes the height `modifier` gives it. */
@Composable
fun GFootedPanel(modifier: Modifier = Modifier, foot: @Composable RowScope.() -> Unit, content: @Composable () -> Unit) {
    Column(modifier.fillMaxWidth().gGlassCard(RoundedCornerShape(12.dp)).padding(12.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
        Box(Modifier.weight(1f).fillMaxWidth()) { content() }
        Row(Modifier.fillMaxWidth().height(28.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp), content = foot)
    }
}

/** A card that floats over the page to say something important: its icon, its title, why, and its buttons at the end. Opaque. */
@Composable
fun GFloatingCard(title: String, detail: String, icon: String, tint: Color, modifier: Modifier = Modifier, actions: @Composable RowScope.() -> Unit) {
    val colors = G.colors
    Column(modifier.widthIn(max = 420.dp).gGlassCard(RoundedCornerShape(GRadius.lg), ground = G.surfaceOpaque).padding(20.dp),
        verticalArrangement = Arrangement.spacedBy(14.dp)) {
        Row(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
            GIcon(icon, null, tint = tint, modifier = Modifier.size(26.dp))
            Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
                Text(title, style = G.type.title3, color = colors.textPrimary)
                Text(detail, style = G.type.callout, color = colors.textSecondary)
            }
        }
        Row(horizontalArrangement = Arrangement.spacedBy(10.dp), verticalAlignment = Alignment.CenterVertically) {
            Spacer(Modifier.weight(1f))
            actions()
        }
    }
}

/** What must be done before going on (accept the rules), in place of what it opens: its icon, why, the word that does it. */
@Composable
fun GPromptRow(title: String, detail: String, icon: String, actionTitle: String, modifier: Modifier = Modifier, onClick: () -> Unit) {
    val colors = G.colors
    Row(modifier.fillMaxWidth().gGlassCard(RoundedCornerShape(GRadius.lg), tint = colors.accent).clickable(role = Role.Button, onClick = onClick).padding(14.dp),
        verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
        GIcon(icon, null, tint = colors.accent, modifier = Modifier.size(22.dp))
        Column(Modifier.weight(1f)) {
            Text(title, style = G.type.callout.copy(fontWeight = FontWeight.SemiBold), color = colors.textPrimary)
            Text(detail, style = G.type.caption, color = colors.textSecondary)
        }
        Text(actionTitle, style = G.type.callout.copy(fontWeight = FontWeight.SemiBold), color = colors.accentText)
    }
}

/** A few words in a block of their own ground (a warning, an address, a status), an icon before them if any. */
@Composable
fun GTextBlock(text: String, ground: Color, modifier: Modifier = Modifier, style: TextStyle = G.type.callout, color: Color = G.colors.textSecondary,
               radius: Dp = GRadius.lg, padding: PaddingValues = PaddingValues(14.dp), maxLines: Int = Int.MAX_VALUE,
               icon: String? = null) {
    Row(modifier.fillMaxWidth().background(ground, RoundedCornerShape(radius)).padding(padding), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        if (icon != null) GIcon(icon, null, tint = G.colors.textDiscret, modifier = Modifier.size(16.dp))
        Text(text, style = style, color = color, maxLines = maxLines)
    }
}

/** Something to allow or to know, laid over the page: its icon, why, the words that do it, a cross. */
@Composable
fun GAskBanner(text: String, icon: String, actionTitle: String, onAction: () -> Unit, closeTitle: String, onClose: () -> Unit, modifier: Modifier = Modifier) {
    val shape = RoundedCornerShape(16.dp)
    Row(modifier.clip(shape).background(G.surfaceOpaque).border(1.dp, G.colors.border, shape).padding(start = 14.dp, end = 6.dp, top = 8.dp, bottom = 8.dp),
        verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
        GIcon(icon, null, tint = G.colors.textSecondary, modifier = Modifier.size(16.dp))
        Text(text, style = G.type.caption, color = G.colors.textPrimary, modifier = Modifier.weight(1f, fill = false))
        GTextLink(actionTitle, onAction, shape = CircleShape, padding = PaddingValues(horizontal = 8.dp, vertical = 4.dp))
        GDiscButton("xmark", closeTitle, onClose, size = 28.dp, inset = 6.dp, tint = G.colors.textDiscret)
    }
}

@Composable
fun GIntroCard(title: String, message: String, modifier: Modifier = Modifier, action: @Composable () -> Unit = {}, visual: @Composable () -> Unit) {
    Column(modifier.fillMaxWidth().gGlassCard(RoundedCornerShape(12.dp)).padding(vertical = 28.dp, horizontal = 18.dp),
        horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(12.dp)) {
        visual()
        Text(title, style = G.type.title3, color = G.colors.textPrimary)
        Text(message, style = G.type.callout, color = G.colors.textSecondary, textAlign = TextAlign.Center)
        action()
    }
}
