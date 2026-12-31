package com.masmarino.gabarit

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

/** `icon`: a name of `GIcon`. */
data class GWeatherLabel(val icon: String, val text: String)

/** The weather at the top of its page: the temperature, a sentence, a few labels, and the sky drawn large. */
@Composable
fun GWeatherHeader(value: String, symbol: String, lines: List<String>, modifier: Modifier = Modifier, labels: List<GWeatherLabel> = emptyList()) {
    val ink = G.colors.textPrimary
    val sizes = GWeatherSizes.current()
    val tall = GWeatherSizes.tall
    Box(modifier.fillMaxWidth()) {
        GWeatherSymbol(symbol, null, Modifier.align(Alignment.TopEnd).offset(x = if (sizes.large) 0.dp else 36.dp, y = (-10).dp).alpha(if (tall) 0.35f else 1f),
            size = sizes.sky.dp)
        Column {
            Text(value, style = G.type.largeTitle.copy(fontSize = sizes.temperature.sp, lineHeight = (sizes.temperature * 1.12f).sp), color = ink, maxLines = 1)
            Text(lines.joinToString("\n"), style = G.type.title3.copy(fontSize = sizes.sentence.sp, lineHeight = (sizes.sentence * 1.25f).sp), color = ink,
                modifier = Modifier.padding(end = if (tall) 0.dp else (sizes.sky * 0.7f).dp).semantics { heading() })
            FlowRow(Modifier.padding(top = 12.dp), Arrangement.spacedBy(6.dp), Arrangement.spacedBy(6.dp)) {
                for (label in labels) Row(
                    Modifier.background(Color.White.copy(alpha = if (G.isDark) 0.09f else 0.62f), RoundedCornerShape(10.dp)).padding(horizontal = 9.dp, vertical = 5.dp)
                        .semantics(mergeDescendants = true) {},
                    Arrangement.spacedBy(5.dp), Alignment.CenterVertically,
                ) {
                    GIcon(label.icon, size = sizes.detail + 1f, color = ink)
                    Text(label.text, style = G.type.subheadline.copy(fontSize = sizes.detail.sp, fontWeight = FontWeight.Medium), color = ink, maxLines = 1)
                }
            }
        }
    }
}
