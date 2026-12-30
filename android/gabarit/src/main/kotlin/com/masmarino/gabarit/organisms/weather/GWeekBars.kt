package com.masmarino.gabarit

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import kotlin.math.roundToInt

/** A short name for the eye, the whole day for a screen reader. */
data class GWeekDay(val name: String, val spoken: String, val low: Float, val high: Float, val symbol: String)

/** The days side by side, each from its lowest to its highest temperature on one scale. */
@Composable
fun GWeekBars(days: List<GWeekDay>, selected: Int, onSelect: (Int) -> Unit, modifier: Modifier = Modifier) {
    if (days.isEmpty()) return
    val high = days.maxOf { it.high }
    val step = 76.dp / (high - days.minOf { it.low }).coerceAtLeast(1f)
    val colors = G.colors
    val label = 20.dp * LocalDensity.current.fontScale
    Row(modifier.fillMaxWidth().selectableGroup()) {
        days.forEachIndexed { at, day ->
            val chosen = at == selected
            Column(
                Modifier.weight(1f).clip(RoundedCornerShape(GRadius.glass))
                    .background(if (chosen) colors.textPrimary.copy(alpha = 0.07f) else Color.Transparent)
                    .selectable(chosen, role = Role.Tab) { onSelect(at) }
                    .semantics { contentDescription = day.spoken }
                    .padding(vertical = 10.dp),
                horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(6.dp),
            ) {
                Column(Modifier.clearAndSetSemantics {}.height(80.dp + label * 2).padding(top = step * (high - day.high)),
                    horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(2.dp)) {
                    Text("${day.high.roundToInt()}°", style = G.type.caption.copy(fontWeight = FontWeight.SemiBold), color = colors.textPrimary, maxLines = 1, softWrap = false)
                    Box(Modifier.size(10.dp, (step * (day.high - day.low)).coerceAtLeast(10.dp)).clip(CircleShape)
                        .background(Brush.verticalGradient(listOf(gTemperatureColor(day.high, G.isDark), gTemperatureColor(day.low, G.isDark)))))
                    Text("${day.low.roundToInt()}°", style = G.type.caption, color = colors.textSecondary, maxLines = 1, softWrap = false)
                }
                GWeatherSymbol(day.symbol, null, size = 20.dp, cloud = if (G.isDark) Color(0xFFDBDFE6) else Color(0xFF9AA5B4))
                Text(day.name, style = G.type.caption.copy(fontWeight = if (chosen) FontWeight.SemiBold else FontWeight.Normal), color = colors.textPrimary,
                    maxLines = 1, softWrap = false, modifier = Modifier.clearAndSetSemantics {})
            }
        }
    }
}
