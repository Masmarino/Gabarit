package com.masmarino.gabarit

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.ProgressBarRangeInfo
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.progressBarRangeInfo
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.setProgress
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import kotlin.math.roundToInt

/** A number to raise or lower: the title, then two buttons on either side of the value, in a field. Said as one value. */
@Composable
fun GStepper(title: String, value: Int, onValueChange: (Int) -> Unit, range: IntRange, modifier: Modifier = Modifier,
             decrease: String = "−", increase: String = "+") {
    val colors = G.colors
    val shape = RoundedCornerShape(GRadius.pill)
    Row(
        modifier.fillMaxWidth().heightIn(min = GControlMetrics.touchTarget)
            .semantics(mergeDescendants = true) {
                contentDescription = title
                stateDescription = value.toString()
                progressBarRangeInfo = ProgressBarRangeInfo(value.toFloat(), range.first.toFloat()..range.last.toFloat(), range.last - range.first - 1)
                setProgress { target -> onValueChange(target.roundToInt().coerceIn(range)); true }
            },
        verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Text(title, style = G.type.body, color = colors.textPrimary, modifier = Modifier.weight(1f))
        Row(Modifier.height(GControlMetrics.compact)
            .gControlGlass(shape, false).clip(shape),
            verticalAlignment = Alignment.CenterVertically) {
            StepperButton("minus", decrease, value > range.first) { onValueChange((value - 1).coerceIn(range)) }
            Box(Modifier.width(1.dp).fillMaxHeight().background(colors.hairline))
            Text(value.toString(), style = G.type.body.copy(fontFeatureSettings = "tnum"), color = colors.textPrimary,
                modifier = Modifier.widthIn(min = 40.dp).padding(horizontal = 6.dp), maxLines = 1,
                textAlign = TextAlign.Center)
            Box(Modifier.width(1.dp).fillMaxHeight().background(colors.hairline))
            StepperButton("plus", increase, value < range.last) { onValueChange((value + 1).coerceIn(range)) }
        }
    }
}

@Composable
private fun StepperButton(symbol: String, label: String, enabled: Boolean, onClick: () -> Unit) {
    val colors = G.colors
    val interaction = remember { MutableInteractionSource() }
    val pressed = interaction.gPressed()
    Box(Modifier.width(GControlMetrics.compact + 8.dp).fillMaxHeight().background(if (pressed) colors.press else Color.Transparent)
        .alpha(if (enabled) 1f else GOpacity.disabled)
        .clickable(interaction, indication = null, enabled = enabled, role = Role.Button, onClickLabel = label, onClick = onClick),
        contentAlignment = Alignment.Center) {
        GIcon(symbol, size = 11f, weight = FontWeight.SemiBold, color = colors.textPrimary)
    }
}
