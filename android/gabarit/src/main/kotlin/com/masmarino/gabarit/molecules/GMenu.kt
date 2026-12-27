package com.masmarino.gabarit

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.DropdownMenu
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.DpOffset
import androidx.compose.ui.unit.dp

/** A bubble menu under what opens it; its lines go in a `GMenu`. */
@Composable
fun GDropdownMenu(expanded: Boolean, onDismiss: () -> Unit, modifier: Modifier = Modifier, offset: DpOffset = DpOffset(0.dp, 4.dp),
                  content: @Composable ColumnScope.() -> Unit) {
    DropdownMenu(expanded, onDismiss, modifier, offset = offset, shape = RoundedCornerShape(GRadius.glass), containerColor = G.surfaceOpaque,
        tonalElevation = 0.dp, shadowElevation = 8.dp, border = gLiquidBorder(), content = content)
}

@Composable
internal fun gLiquidBorder(): BorderStroke {
    val colors = G.colors
    if (G.highContrast) return BorderStroke(1.dp, colors.border)
    // Light on light shows nothing: a light ground's menu keeps a hint of the ink at its edge.
    val soft = if (G.isDark) Color.Transparent else colors.ink.copy(alpha = 0.08f)
    return BorderStroke(1.dp, Brush.verticalGradient(0f to colors.liquidRimTop, 0.5f to soft, 1f to colors.liquidRimBottom))
}

/** A bubble menu's lines, in a `GDropdownMenu`. */
@Composable
fun GMenu(items: List<@Composable () -> Unit>) {
    Column(Modifier.widthIn(min = 240.dp).background(G.surfaceOpaque).padding(vertical = 4.dp)) {
        items.forEach { item -> item() }
    }
}
