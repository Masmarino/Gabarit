package com.masmarino.gabarit

import androidx.compose.foundation.background
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

/** A part of the day: its temperature, its weather, and its sky hour after hour. */
data class GDayMoment(val name: String, val value: String, val symbol: String, val sky: List<String>)

/** `chance`: of rain, from 0 to 1; the hour fills with it. `rain`: the same in words, empty when there is nothing to say. */
data class GForecastHour(val name: String, val symbol: String, val value: String, val chance: Float = 0f, val rain: String = "", val current: Boolean = false)

/** A day on one card: its parts side by side, then the hours of the chosen one. */
@Composable
fun GDayForecast(moments: List<GDayMoment>, chosen: Int, onChoose: (Int) -> Unit, note: String, hours: List<GForecastHour>, modifier: Modifier = Modifier) {
    val sizes = GWeatherSizes.current()
    Column(modifier.fillMaxWidth().gGlassCard(RoundedCornerShape(GRadius.lg)).padding(if (sizes.large) 8.dp else 6.dp), Arrangement.spacedBy(4.dp)) {
        // Large letters go on two rows.
        moments.indices.chunked(if (GWeatherSizes.tall) 2 else 4).forEach { row ->
            Row(horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                for (index in row) Moment(moments[index], index == chosen, { onChoose(index) }, sizes, Modifier.weight(1f))
            }
        }
        Column(Modifier.padding(horizontal = if (sizes.large) 12.dp else 8.dp).padding(top = 9.dp, bottom = 6.dp), Arrangement.spacedBy(10.dp)) {
            Text(note, style = G.type.headline.copy(fontSize = sizes.name.sp), color = G.colors.textPrimary)
            Hours(hours, sizes)
        }
    }
}

@Composable
private fun Moment(moment: GDayMoment, chosen: Boolean, onClick: () -> Unit, sizes: GWeatherSizes, modifier: Modifier) {
    val colors = G.colors
    Column(
        modifier.clip(RoundedCornerShape(GRadius.md)).background(if (chosen) colors.textPrimary.copy(alpha = 0.07f) else Color.Transparent)
            .selectable(chosen, role = Role.Tab, onClick = onClick).padding(horizontal = if (sizes.large) 12.dp else 7.dp, vertical = 9.dp),
        Arrangement.spacedBy(6.dp),
    ) {
        Text(moment.name, style = G.type.subheadline.copy(fontSize = sizes.detail.sp, fontWeight = if (chosen) FontWeight.SemiBold else FontWeight.Normal),
            color = if (chosen) colors.textPrimary else colors.textSecondary, maxLines = 1, overflow = TextOverflow.Ellipsis)
        Row(horizontalArrangement = Arrangement.spacedBy(if (sizes.large) 10.dp else 4.dp), verticalAlignment = Alignment.CenterVertically) {
            Text(moment.value, style = G.type.title3.copy(fontSize = sizes.moment.sp), color = colors.textPrimary, maxLines = 1)
            GWeatherSymbol(moment.symbol, null, size = gTextScaled(sizes.momentSymbol))
        }
        GSkyRibbon(moment.sky, if (sizes.large) 12.dp else 9.dp)
    }
}

@Composable
private fun Hours(hours: List<GForecastHour>, sizes: GWeatherSizes) = BoxWithConstraints(Modifier.fillMaxWidth()) {
    val colors = G.colors
    val gap = if (sizes.large) 8.dp else 4.dp
    val water = GSky.Rain.color.copy(alpha = 0.26f)
    val wet = hours.any { it.rain.isNotEmpty() }
    // Large letters scroll sideways instead of being cut.
    val share = (maxWidth - gap * (hours.size - 1).coerceAtLeast(0)) / hours.size.coerceAtLeast(1)
    val least = gTextScaled(sizes.detail * 3.6f)
    Row(Modifier.horizontalScroll(rememberScrollState()), Arrangement.spacedBy(gap)) {
        for (hour in hours) Column(
            Modifier.width(maxOf(share, least)).clip(RoundedCornerShape(GRadius.md)).background(colors.textPrimary.copy(alpha = 0.04f))
                .drawBehind { size.height.let { drawRect(water, Offset(0f, it * (1 - hour.chance)), Size(size.width, it * hour.chance)) } }
                .padding(vertical = 8.dp).semantics(mergeDescendants = true) {},
            Arrangement.spacedBy(4.dp), Alignment.CenterHorizontally,
        ) {
            Text(hour.name, style = G.type.subheadline.copy(fontSize = sizes.detail.sp, fontWeight = if (hour.current) FontWeight.SemiBold else FontWeight.Normal),
                color = if (hour.current) colors.accentText else colors.textSecondary, maxLines = 1)
            GWeatherSymbol(hour.symbol, null, size = gTextScaled(sizes.hourSymbol))
            Text(hour.value, style = G.type.title3.copy(fontSize = sizes.hour.sp), color = colors.textPrimary, maxLines = 1)
            if (wet) Text(hour.rain, style = G.type.footnote.copy(fontSize = sizes.small.sp, fontWeight = FontWeight.SemiBold), color = rainText, maxLines = 1)
        }
    }
}
