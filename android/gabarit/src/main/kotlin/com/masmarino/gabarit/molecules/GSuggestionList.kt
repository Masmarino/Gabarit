package com.masmarino.gabarit

import androidx.compose.animation.animateContentSize
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp

/** Above a message's field, what could finish the word (people, emoji): a quiet title, a row for each. On glass, or `opaque`. */
@Composable
fun <T> GSuggestionList(title: String, items: List<T>, clickLabel: (T) -> String, onPick: (T) -> Unit, modifier: Modifier = Modifier, opaque: Boolean = false,
                        row: @Composable RowScope.(T) -> Unit) {
    val shape = RoundedCornerShape(if (opaque) GRadius.lg else 14.dp)
    Column(modifier.fillMaxWidth().padding(bottom = 6.dp)
        .then(if (opaque) Modifier.shadow(10.dp, shape).clip(shape).background(G.surfaceOpaque, shape).border(1.dp, G.colors.hairline, shape).animateContentSize()
            else Modifier.gGlassCard(shape)).padding(bottom = 6.dp)) {
        Text(title, style = G.type.caption2.copy(fontWeight = FontWeight.SemiBold), color = G.colors.textDiscret,
            modifier = Modifier.padding(start = 14.dp, end = 14.dp, top = 8.dp, bottom = 4.dp))
        items.forEach { item ->
            Row(Modifier.fillMaxWidth().clickable(role = Role.Button, onClickLabel = clickLabel(item)) { onPick(item) }.padding(horizontal = 12.dp, vertical = 6.dp),
                verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp)) { row(item) }
        }
    }
}

/** A row's words in a `GSuggestionList`: a name, and a quieter line under it. */
@Composable
fun RowScope.GSuggestionLabel(title: String, detail: String? = null) {
    Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(1.dp)) {
        Text(title, style = G.type.callout.copy(fontWeight = FontWeight.Medium), color = G.colors.textPrimary, maxLines = 1, overflow = TextOverflow.Ellipsis)
        if (detail != null) Text(detail, style = G.type.caption2, color = G.colors.textDiscret, maxLines = 1, overflow = TextOverflow.Ellipsis)
    }
}
