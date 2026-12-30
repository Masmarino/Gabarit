package com.masmarino.gabarit

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

/** A part of the day on the colour of its weather. Choosing it shows its hours. */
@Composable
fun GMomentCard(name: String, value: String, symbol: String, note: String, chosen: Boolean, onClick: () -> Unit, modifier: Modifier = Modifier) {
    val ink = G.colors.textPrimary
    val shape = RoundedCornerShape(GRadius.lg)
    Column(
        modifier.clip(shape).background(GWeatherTone.of(symbol).ground)
            .then(if (chosen) Modifier.border(2.dp, G.colors.accentText, shape) else Modifier)
            .selectable(chosen, role = Role.Tab, onClick = onClick).padding(14.dp),
        verticalArrangement = Arrangement.spacedBy(4.dp),
    ) {
        Text(name, style = G.type.headline.copy(fontSize = 15.sp), color = ink, maxLines = 2, overflow = TextOverflow.Ellipsis)
        Row(Modifier.fillMaxWidth(), Arrangement.SpaceBetween, Alignment.CenterVertically) {
            Text(value, style = G.type.largeTitle.copy(fontSize = 36.sp, lineHeight = 44.sp), color = ink, maxLines = 1)
            GWeatherSymbol(symbol, null, size = 46.dp)
        }
        Text(note, style = G.type.subheadline, color = ink, maxLines = 2, overflow = TextOverflow.Ellipsis)
    }
}
