package com.masmarino.gabarit

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp

/** `icon`: a name of `GIcon`. */
data class GWeatherFigure(val icon: String, val title: String, val value: String, val note: String)

/** Measures in a grid: each one large, with a word to understand it. */
@Composable
fun GWeatherFigures(figures: List<GWeatherFigure>, columns: Int, modifier: Modifier = Modifier) {
    val colors = G.colors
    val line = colors.textPrimary.copy(alpha = 0.09f)
    val count = columns.coerceAtLeast(1)
    Column(modifier.fillMaxWidth().gGlassCard(RoundedCornerShape(GRadius.lg)).padding(vertical = 6.dp)) {
        for (row in figures.chunked(count)) Row {
            for (index in 0 until count) Column(
                Modifier.weight(1f).drawBehind { if (index > 0) drawLine(line, Offset.Zero, Offset(0f, size.height), 1.dp.toPx()) }
                    .padding(horizontal = 16.dp, vertical = 10.dp).semantics(mergeDescendants = true) {},
                Arrangement.spacedBy(2.dp),
            ) {
                row.getOrNull(index)?.let { figure ->
                    Row(horizontalArrangement = Arrangement.spacedBy(7.dp), verticalAlignment = Alignment.CenterVertically) {
                        GIcon(figure.icon, size = 15f, color = colors.textSecondary)
                        Text(figure.title, style = G.type.subheadline, color = colors.textSecondary, maxLines = 1)
                    }
                    Text(figure.value, style = G.type.title2, color = colors.textPrimary, maxLines = 1, overflow = TextOverflow.Ellipsis)
                    Text(figure.note, style = G.type.subheadline, color = colors.textSecondary, maxLines = 1, overflow = TextOverflow.Ellipsis)
                }
            }
        }
    }
}
