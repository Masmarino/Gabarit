package com.masmarino.gabarit

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/** A fine line across; `inset`: it begins under the text, not under the icon. */
@Composable
fun GDivider(modifier: Modifier = Modifier, inset: Dp = 0.dp, color: Color = G.colors.hairline) {
    Box(modifier.fillMaxWidth().padding(start = inset).height(1.dp).background(color))
}

/** A line with a word in its middle (a day, "New"); `strong`: in the accent. A heading for screen readers. */
@Composable
fun GLabeledDivider(title: String, modifier: Modifier = Modifier, strong: Boolean = false) {
    val colors = G.colors
    val line = if (strong) colors.accent.copy(alpha = 0.6f) else colors.hairline
    Row(modifier.fillMaxWidth().padding(horizontal = 20.dp, vertical = 10.dp).semantics { heading() },
        verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp)) {
        Box(Modifier.weight(1f).height(1.dp).background(line))
        Text(title, style = G.type.caption.copy(fontWeight = if (strong) FontWeight.SemiBold else FontWeight.Medium),
            color = if (strong) colors.accentText else colors.textDiscret)
        Box(Modifier.weight(1f).height(1.dp).background(line))
    }
}

/** An upright bar of colour at the start of something (an appointment, a quote); its height comes from `modifier`. */
@Composable
fun GColorBar(color: Color, modifier: Modifier = Modifier, width: Dp = 3.dp, shape: Shape = RoundedCornerShape(2.dp)) {
    Box(modifier.width(width).background(color, shape))
}
