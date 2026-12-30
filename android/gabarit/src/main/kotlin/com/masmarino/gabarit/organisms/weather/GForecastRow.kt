package com.masmarino.gabarit

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

/** A coming day in a list: its date, its weather in words, its highest and lowest temperature. `rain`: the chance of it, or empty. */
@Composable
fun GForecastRow(name: String, date: String, symbol: String, note: String, high: String, low: String, onClick: () -> Unit,
                 modifier: Modifier = Modifier, rain: String = "") {
    val colors = G.colors
    Row(
        modifier.fillMaxWidth().clip(RoundedCornerShape(GRadius.md)).clickable(role = Role.Button, onClick = onClick)
            .padding(horizontal = 12.dp, vertical = 9.dp),
        Arrangement.spacedBy(12.dp), Alignment.CenterVertically,
    ) {
        GWeatherSymbol(symbol, null, size = 38.dp)
        Column(Modifier.weight(1f), Arrangement.spacedBy(2.dp)) {
            // Large letters go to the next line.
            FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                Text(name, style = G.type.headline, color = colors.textPrimary, maxLines = 1, modifier = Modifier.alignByBaseline())
                Text(date, style = G.type.subheadline, color = colors.textSecondary, maxLines = 1, modifier = Modifier.alignByBaseline())
            }
            FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                Text(note, style = G.type.subheadline, color = colors.textSecondary)
                if (rain.isNotEmpty()) Text(rain, style = G.type.subheadline.copy(fontWeight = FontWeight.SemiBold), color = rainText, maxLines = 1)
            }
        }
        Text(high, style = G.type.title2, color = colors.textPrimary, maxLines = 1)
        Text(low, style = G.type.title3.copy(fontSize = 18.sp), color = colors.textSecondary, maxLines = 1, textAlign = TextAlign.End,
            modifier = Modifier.widthIn(min = 36.dp * LocalDensity.current.fontScale))
    }
}
