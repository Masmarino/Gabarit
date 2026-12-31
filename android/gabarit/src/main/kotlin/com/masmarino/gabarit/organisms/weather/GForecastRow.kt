package com.masmarino.gabarit

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

/**
 * A coming day in a list: its date, its weather in words, its sky from morning to night, its highest and lowest temperature.
 * `sky`: the symbols of its parts. `rain`: the chance of it, or empty.
 */
@Composable
fun GForecastRow(name: String, date: String, symbol: String, note: String, high: String, low: String, onClick: () -> Unit,
                 modifier: Modifier = Modifier, sky: List<String> = emptyList(), rain: String = "") {
    val colors = G.colors
    val sizes = GWeatherSizes.current()
    val tall = GWeatherSizes.tall
    val ribbon = @Composable { place: Modifier ->
        Column(place.width(if (sizes.large) 84.dp else 62.dp), Arrangement.spacedBy(3.dp)) {
            if (rain.isNotEmpty()) Text(rain, style = G.type.subheadline.copy(fontSize = sizes.small.sp, lineHeight = (sizes.small * 1.25f).sp, fontWeight = FontWeight.SemiBold),
                color = rainText, maxLines = 1)
            if (sky.isNotEmpty()) GSkyRibbon(sky, 7.dp)
        }
    }
    Row(
        modifier.fillMaxWidth().clip(RoundedCornerShape(GRadius.md)).clickable(role = Role.Button, onClick = onClick)
            .padding(horizontal = 12.dp, vertical = if (sizes.large) 10.dp else 8.dp),
        Arrangement.spacedBy(11.dp), Alignment.CenterVertically,
    ) {
        GWeatherSymbol(symbol, null, size = gTextScaled(sizes.rowSymbol))
        Column(Modifier.weight(1f), Arrangement.spacedBy(2.dp)) {
            FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                Text(name, style = G.type.headline.copy(fontSize = sizes.name.sp), color = colors.textPrimary, maxLines = 1, modifier = Modifier.alignByBaseline())
                Text(date, style = G.type.subheadline.copy(fontSize = sizes.detail.sp), color = colors.textSecondary, maxLines = 1, modifier = Modifier.alignByBaseline())
            }
            Text(note, style = G.type.subheadline.copy(fontSize = sizes.detail.sp), color = colors.textSecondary, maxLines = if (tall) 2 else 1, overflow = TextOverflow.Ellipsis)
            // Large letters leave no room beside them.
            if (tall) ribbon(Modifier.padding(top = 4.dp))
        }
        if (!tall) ribbon(Modifier)
        Text(high, style = G.type.title3.copy(fontSize = sizes.high.sp), color = colors.textPrimary, maxLines = 1, textAlign = TextAlign.End,
            modifier = Modifier.widthIn(min = gTextScaled(sizes.high * 1.9f)))
        Text(low, style = G.type.title3.copy(fontSize = sizes.low.sp), color = colors.textSecondary, maxLines = 1, textAlign = TextAlign.End,
            modifier = Modifier.widthIn(min = gTextScaled(sizes.low * 1.7f)))
    }
}
