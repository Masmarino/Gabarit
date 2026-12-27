package com.masmarino.gabarit

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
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
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp

/** The message one answers. `onInk`: on one's own dark bubble; `description`: said in place of its parts. */
@Composable
fun GMessageQuote(author: String, text: GInlineText, description: String, onInk: Boolean, modifier: Modifier = Modifier) {
    val colors = G.colors
    Row(
        modifier.height(IntrinsicSize.Min).background(if (onInk) Color.White.copy(alpha = 0.10f) else colors.track.faded(0.6f), RoundedCornerShape(GRadius.md))
            .padding(6.dp).clearAndSetSemantics { contentDescription = description },
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        GColorBar(if (onInk) Color.White.copy(alpha = 0.6f) else colors.accent, Modifier.fillMaxHeight(), shape = CircleShape)
        Column {
            Text(author, style = G.type.caption.copy(fontWeight = FontWeight.SemiBold),
                color = if (onInk) Color.White.copy(alpha = 0.9f) else colors.accentText, maxLines = 1, overflow = TextOverflow.Ellipsis)
            Text(text.text, inlineContent = text.images, style = G.type.callout,
                color = if (onInk) Color.White.copy(alpha = 0.75f) else colors.textSecondary, maxLines = 2, overflow = TextOverflow.Ellipsis)
        }
    }
}

/** Above a message's field: what one answers or edits, one line of it, and a cross that gives up. */
@Composable
fun GReplyBar(icon: String, title: String, text: GInlineText, cancelTitle: String, onCancel: () -> Unit, modifier: Modifier = Modifier) {
    val colors = G.colors
    Row(modifier.fillMaxWidth().gGlassCard(RoundedCornerShape(10.dp)).padding(horizontal = 12.dp, vertical = 7.dp),
        verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        GColorBar(colors.accent, Modifier.height(30.dp))
        GIcon(icon, null, tint = colors.accentText, modifier = Modifier.size(16.dp))
        Column(Modifier.weight(1f)) {
            Text(title, style = G.type.caption.copy(fontWeight = FontWeight.SemiBold), color = colors.accentText)
            Text(text.text, inlineContent = text.images, style = G.type.callout, color = colors.textSecondary, maxLines = 1, overflow = TextOverflow.Ellipsis)
        }
        GDiscButton("xmark", cancelTitle, onCancel, ground = colors.track, small = true)
    }
}

/** What a message answers when it is a picture or a story: a tall thumbnail (`thumbnail`), a small title, two lines. */
@Composable
fun GThumbnailQuote(title: String, text: String, modifier: Modifier = Modifier, thumbnail: @Composable () -> Unit) {
    val shape = RoundedCornerShape(12.dp)
    Row(modifier.clip(shape).gGlassCard(shape).padding(8.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        thumbnail()
        Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
            Text(title, style = G.type.caption2.copy(fontWeight = FontWeight.SemiBold), color = G.colors.accentText)
            Text(text, style = G.type.caption, color = G.colors.textSecondary, maxLines = 2, overflow = TextOverflow.Ellipsis)
        }
    }
}
