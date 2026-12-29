package com.masmarino.gabarit

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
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
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/** The words of a player's controls, for screen readers. */
data class GPlayerWords(val open: String, val play: String, val pause: String, val previous: String, val next: String)

/** The head of a record's page: its cover in its glow, its title, whose it is, what to do with it. */
@Composable
fun GMediaHeader(title: String, modifier: Modifier = Modifier, detail: String = "", glow: Color = G.colors.accent, round: Boolean = false,
                 actions: @Composable RowScope.() -> Unit, cover: @Composable (Dp) -> Unit) =
    Column(modifier.fillMaxWidth().padding(top = 8.dp), Arrangement.spacedBy(10.dp), Alignment.CenterHorizontally) {
        Box(Modifier.gCoverGlow(230.dp, glow, round)) { cover(230.dp) }
        Text(title, Modifier.semantics { heading() }, style = G.type.title2, color = G.colors.ink, textAlign = TextAlign.Center)
        if (detail.isNotEmpty()) Text(detail, style = G.type.callout, color = G.colors.accentText, textAlign = TextAlign.Center)
        Row(Modifier.widthIn(max = 480.dp).fillMaxWidth().padding(top = 4.dp), Arrangement.spacedBy(12.dp), Alignment.CenterVertically, actions)
    }

/** What plays, over the tabs: touching it opens the player. */
@Composable
fun GMiniPlayer(title: String, detail: String, playing: Boolean, words: GPlayerWords, onOpen: () -> Unit, onPlay: () -> Unit, onNext: () -> Unit,
                modifier: Modifier = Modifier, backdrop: GBackdrop? = null, cover: @Composable (Dp) -> Unit) {
    val colors = G.colors
    Row(modifier.widthIn(max = 520.dp).fillMaxWidth().padding(horizontal = 12.dp).height(54.dp).gLiquidGlass(CircleShape, backdrop, keepGlass = true).clip(CircleShape)
        .clickable(role = Role.Button, onClickLabel = words.open, onClick = onOpen).padding(start = 14.dp, end = 6.dp),
        Arrangement.spacedBy(10.dp), Alignment.CenterVertically) {
        cover(36.dp)
        Column(Modifier.weight(1f)) {
            Text(title, style = G.type.subheadline.copy(fontWeight = FontWeight.SemiBold), color = colors.ink, maxLines = 1, overflow = TextOverflow.Ellipsis)
            if (detail.isNotEmpty()) Text(detail, style = G.type.caption, color = colors.ink2, maxLines = 1, overflow = TextOverflow.Ellipsis)
        }
        Row {
            GQuietButton(if (playing) "pause.fill" else "play.fill", if (playing) words.pause else words.play, onPlay, tint = colors.ink)
            GQuietButton("forward.fill", words.next, onNext, iconSize = 18.dp, tint = colors.ink)
        }
    }
}

/** A player's controls over a cover's colours: `start` and `end` hold its toggles. */
@Composable
fun GPlayerControls(playing: Boolean, words: GPlayerWords, onPrevious: () -> Unit, onPlay: () -> Unit, onNext: () -> Unit, modifier: Modifier = Modifier,
                    start: @Composable () -> Unit = {}, end: @Composable () -> Unit = {}) =
    Row(modifier.fillMaxWidth(), Arrangement.SpaceBetween, Alignment.CenterVertically) {
        start()
        Control("backward.fill", words.previous, 56.dp, 30.dp, onPrevious)
        Control(if (playing) "pause.fill" else "play.fill", if (playing) words.pause else words.play, 72.dp, 50.dp, onPlay)
        Control("forward.fill", words.next, 56.dp, 30.dp, onNext)
        end()
    }

@Composable
private fun Control(icon: String, title: String, size: Dp, iconSize: Dp, onClick: () -> Unit) =
    Box(Modifier.size(size).clip(CircleShape).clickable(role = Role.Button, onClick = onClick), contentAlignment = Alignment.Center) {
        GIcon(icon, title, tint = Color.White, modifier = Modifier.size(iconSize))
    }

/** A few words over a cover's colours (a timer, an output), on a clear patch when they are `on`. */
@Composable
fun GMediaChip(icon: String, title: String, on: Boolean, modifier: Modifier = Modifier, text: String = "", onClick: () -> Unit) =
    Row(modifier.height(GControlMetrics.touchTarget).clickable(interactionSource = null, indication = null, role = Role.Button, onClick = onClick),
        verticalAlignment = Alignment.CenterVertically) {
        Row(Modifier.height(34.dp).background(Color.White.copy(alpha = if (on) 0.22f else 0f), RoundedCornerShape(9.dp)).padding(horizontal = 10.dp),
            Arrangement.spacedBy(5.dp), Alignment.CenterVertically) {
            val tint = Color.White.copy(alpha = if (on) 1f else 0.6f)
            GIcon(icon, title, tint = tint, modifier = Modifier.size(20.dp))
            if (text.isNotEmpty()) Text(text, style = G.type.caption.copy(fontWeight = FontWeight.SemiBold, fontFeatureSettings = "tnum"), color = tint)
        }
    }

/** A player's ground: the cover's `tints` melted together, darkened so that white reads on them. */
fun Modifier.gMediaGround(tints: List<Color>): Modifier = drawBehind {
    val first = tints.firstOrNull() ?: Color.Black
    drawRect(first)
    listOf(Offset(0f, 0f), Offset(size.width, size.height * 0.35f), Offset(size.width * 0.1f, size.height)).forEachIndexed { index, center ->
        val tint = tints.getOrElse(index + 1) { first }
        drawRect(Brush.radialGradient(listOf(tint, tint.copy(alpha = 0f)), center, size.maxDimension * 0.7f))
    }
    drawRect(Color.Black.copy(alpha = 0.45f))
}
