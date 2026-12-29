package com.masmarino.gabarit

import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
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
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/** The title over a group of a page's content. */
@Composable
fun GGroupTitle(title: String, modifier: Modifier = Modifier) =
    Text(title, modifier.fillMaxWidth().padding(top = 6.dp).semantics { heading() }, style = G.type.headline, color = G.colors.ink)

/** A record in a line of others: its cover, its title, whose it is. `large`: the page's first choices. */
@Composable
fun GCoverTile(title: String, width: Dp, modifier: Modifier = Modifier, detail: String = "", large: Boolean = false, onLongClick: (() -> Unit)? = null,
               longClickLabel: String? = null, onClick: () -> Unit, cover: @Composable (Dp) -> Unit) =
    Column(modifier.width(width).clip(RoundedCornerShape(GRadius.md))
        .combinedClickable(role = Role.Button, onLongClick = onLongClick, onLongClickLabel = longClickLabel, onClick = onClick),
        verticalArrangement = Arrangement.spacedBy(5.dp)) {
        cover(width)
        OneLine(title, (if (large) G.type.subheadline else G.type.footnote).copy(fontWeight = if (large) FontWeight.SemiBold else FontWeight.Medium), G.colors.ink)
        if (detail.isNotEmpty()) OneLine(detail, if (large) G.type.footnote else G.type.caption2, G.colors.ink2)
    }

/** A record or an artist that opens its page. */
@Composable
fun GCoverRow(title: String, modifier: Modifier = Modifier, detail: String = "", onLongClick: (() -> Unit)? = null, longClickLabel: String? = null, onClick: () -> Unit,
              cover: @Composable (Dp) -> Unit) =
    Row(modifier.mediaRow(onClick, onLongClick, longClickLabel), Arrangement.spacedBy(12.dp), Alignment.CenterVertically) {
        cover(46.dp)
        Names(title, detail, G.colors.ink, Modifier.weight(1f))
        GIcon("chevron.right", null, tint = G.colors.textDiscret, modifier = Modifier.size(14.dp))
    }

/** A song: its cover, or its `number` on its album, and its length; the one that plays (`playing`, in words) stands out. */
@Composable
fun GMediaRow(title: String, modifier: Modifier = Modifier, detail: String = "", number: Int? = null, duration: String? = null, playing: String? = null,
              onLongClick: (() -> Unit)? = null, longClickLabel: String? = null, onClick: () -> Unit, cover: @Composable (Dp) -> Unit = {}) {
    val colors = G.colors
    Row(modifier.mediaRow(onClick, onLongClick, longClickLabel).semantics { if (playing != null) stateDescription = playing },
        Arrangement.spacedBy(12.dp), Alignment.CenterVertically) {
        if (number != null) Text("$number", Modifier.width(26.dp), style = G.type.callout.copy(fontFeatureSettings = "tnum"), color = colors.ink2, textAlign = TextAlign.Center)
        else cover(46.dp)
        Names(title, detail, if (playing != null) colors.accentText else colors.ink, Modifier.weight(1f))
        if (playing != null) GIcon("waveform", null, tint = colors.accentText, modifier = Modifier.size(18.dp))
        else if (duration != null) Text(duration, style = G.type.caption.copy(fontFeatureSettings = "tnum"), color = colors.ink2)
    }
}

@Composable
private fun Modifier.mediaRow(onClick: () -> Unit, onLongClick: (() -> Unit)?, longClickLabel: String?): Modifier =
    fillMaxWidth().clip(RoundedCornerShape(GRadius.md)).combinedClickable(role = Role.Button, onLongClick = onLongClick, onLongClickLabel = longClickLabel, onClick = onClick)
        .heightIn(min = GControlMetrics.touchTarget).padding(vertical = 6.dp)

@Composable
private fun Names(title: String, detail: String, color: Color, modifier: Modifier) = Column(modifier, Arrangement.spacedBy(2.dp)) {
    OneLine(title, G.type.body, color)
    if (detail.isNotEmpty()) OneLine(detail, G.type.caption, G.colors.ink2)
}

@Composable
private fun OneLine(text: String, style: TextStyle, color: Color) = Text(text, style = style, color = color, maxLines = 1, overflow = TextOverflow.Ellipsis)
