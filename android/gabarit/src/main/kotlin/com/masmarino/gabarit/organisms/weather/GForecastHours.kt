package com.masmarino.gabarit

import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp

/** `rain`: empty when there is nothing to say. */
data class GForecastHour(val name: String, val symbol: String, val value: String, val rain: String = "", val current: Boolean = false)

/** A few hours side by side, on one card. */
@Composable
fun GForecastHours(hours: List<GForecastHour>, modifier: Modifier = Modifier) {
    val colors = G.colors
    val wet = hours.any { it.rain.isNotEmpty() }
    BoxWithConstraints(modifier.fillMaxWidth().gGlassCard(RoundedCornerShape(GRadius.lg))) {
        // Large letters scroll sideways instead of being cut.
        val share = (maxWidth - 16.dp) / hours.size.coerceAtLeast(1)
        val least = 44.dp * LocalDensity.current.fontScale
        Row(Modifier.horizontalScroll(rememberScrollState()).padding(horizontal = 8.dp, vertical = 14.dp)) {
            for (hour in hours) Column(Modifier.widthIn(min = maxOf(share, least)).semantics(mergeDescendants = true) {},
                verticalArrangement = Arrangement.spacedBy(6.dp), horizontalAlignment = Alignment.CenterHorizontally) {
                Text(hour.name, style = G.type.subheadline.copy(fontWeight = if (hour.current) FontWeight.SemiBold else FontWeight.Normal),
                    color = if (hour.current) colors.accentText else colors.textPrimary, maxLines = 1)
                GWeatherSymbol(hour.symbol, null, size = 32.dp)
                Text(hour.value, style = G.type.title3, color = colors.textPrimary, maxLines = 1)
                if (wet) Text(hour.rain, style = G.type.footnote.copy(fontWeight = FontWeight.SemiBold), color = rainText, maxLines = 1)
            }
        }
    }
}
