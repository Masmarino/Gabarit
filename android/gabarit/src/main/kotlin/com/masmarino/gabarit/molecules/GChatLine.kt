package com.masmarino.gabarit

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp

/** What one asked the assistant: plain text in the primary colour, at the end of the line. */
@Composable
fun GChatQuestion(text: String, modifier: Modifier = Modifier) {
    Row(modifier.fillMaxWidth(), horizontalArrangement = Arrangement.End) {
        Text(text, style = G.type.body, color = G.colors.onPrimary,
            modifier = Modifier.widthIn(max = 320.dp).background(G.colors.primary, RoundedCornerShape(GRadius.lg)).padding(horizontal = 14.dp, vertical = 10.dp))
    }
}

/** What the assistant answered, on glass, at the start of the line; `content`: its paragraphs, its lists, its code. */
@Composable
fun GChatAnswer(modifier: Modifier = Modifier, content: @Composable ColumnScope.() -> Unit) {
    Row(modifier.fillMaxWidth(), horizontalArrangement = Arrangement.Start) {
        Column(Modifier.widthIn(max = 340.dp).gGlassCard(RoundedCornerShape(GRadius.lg)).padding(horizontal = 14.dp, vertical = 10.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp), content = content)
    }
}

/** An item of an answer's list: its bullet or its number, then its text. */
@Composable
fun GChatListItem(marker: String, content: @Composable () -> Unit) {
    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        Text(marker, style = G.type.body, color = G.colors.accentText)
        content()
    }
}

/** A passage an answer quotes: a bar of the accent before it. */
@Composable
fun GChatQuote(content: @Composable () -> Unit) {
    Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
        GColorBar(G.colors.accent, Modifier.heightIn(min = 20.dp))
        content()
    }
}

/** A piece of code, in a fixed-width face, that scrolls sideways; its language and a way to copy it above. */
@Composable
fun GCodeBlock(code: String, language: String, copyTitle: String, modifier: Modifier = Modifier, onCopy: () -> Unit) {
    val colors = G.colors
    Column(modifier.fillMaxWidth().background(colors.track, RoundedCornerShape(GRadius.md)).padding(10.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Text(language, style = G.type.caption2, color = colors.textDiscret, modifier = Modifier.weight(1f))
            Row(Modifier.clip(RoundedCornerShape(6.dp)).clickable(role = Role.Button, onClick = onCopy).padding(4.dp),
                verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                GIcon("doc.on.doc", null, tint = colors.accentText, modifier = Modifier.size(14.dp))
                Text(copyTitle, style = G.type.caption, color = colors.accentText)
            }
        }
        Text(code, style = G.type.mono, color = colors.textPrimary, modifier = Modifier.horizontalScroll(rememberScrollState()))
    }
}
