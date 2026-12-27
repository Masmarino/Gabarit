package com.masmarino.gabarit

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/** "None" among choices that are drawings or colours: a barred circle. */
@Composable
fun GNoneSymbol(modifier: Modifier = Modifier, color: Color = G.colors.textDiscret) {
    Canvas(modifier.size(24.dp)) {
        val line = 1.8.dp.toPx()
        val radius = size.minDimension / 2 - line
        val gap = radius * 0.7071f
        drawCircle(color, radius, style = Stroke(line))
        drawLine(color, Offset(center.x - gap, center.y - gap), Offset(center.x + gap, center.y + gap), line)
    }
}

/** A colour to choose, a disc: the chosen one ticked in white and circled with its own colour. `name`: said by screen readers. */
@Composable
fun GColorSwatch(color: Color, selected: Boolean, name: String, chosen: String, modifier: Modifier = Modifier, size: Dp = 30.dp, onClick: () -> Unit) {
    Box(
        modifier.border(2.dp, if (selected) color else Color.Transparent, CircleShape).padding(3.dp)
            .size(size).clip(CircleShape).background(color, CircleShape)
            .clickable(role = Role.RadioButton, onClickLabel = name, onClick = onClick)
            .semantics { this.selected = selected },
        contentAlignment = Alignment.Center,
    ) {
        if (selected) GIcon("checkmark", chosen, tint = Color.White, modifier = Modifier.size(16.dp))
    }
}

/** A colour or a pair to choose. `ring`: its rim once chosen, `rim`: otherwise; without a `brush`, the track's grey. */
@Composable
fun GColorDisc(selected: Boolean, name: String, modifier: Modifier = Modifier, brush: Brush = SolidColor(G.colors.track.faded(0.5f)),
               ring: Color = G.colors.accent, ringWidth: Dp = 2.5.dp, rim: Color = G.colors.hairline, onClick: () -> Unit, content: @Composable BoxScope.() -> Unit = {}) {
    Box(modifier.clip(CircleShape).background(brush, CircleShape).border(if (selected) ringWidth else 1.dp, if (selected) ring else rim, CircleShape)
        .semantics { this.selected = selected; contentDescription = name }.clickable(role = Role.RadioButton, onClick = onClick),
        contentAlignment = Alignment.Center, content = content)
}

/** A colour among many, a disc held in a wide ring of the accent once chosen. */
@Composable
fun GRingedSwatch(color: Color, selected: Boolean, name: String, modifier: Modifier = Modifier, size: Dp = 44.dp, onClick: () -> Unit) {
    Box(modifier.size(size).clip(CircleShape)
        .border(if (selected) 3.dp else 0.dp, G.colors.accent, CircleShape).padding(4.dp)
        .background(color, CircleShape)
        .border(1.dp, G.colors.hairline, CircleShape)
        .clickable(role = Role.RadioButton, onClick = onClick)
        .semantics { contentDescription = name; this.selected = selected })
}
