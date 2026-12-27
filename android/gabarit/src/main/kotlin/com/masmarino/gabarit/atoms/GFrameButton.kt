package com.masmarino.gabarit

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp

/** A round icon button of a bar: a circle of glass on the ground, plain in a sheet or on liquid glass. */
@Composable
fun GFrameButton(icon: String, title: String, isOn: Boolean = false, onClick: () -> Unit) {
    val colors = G.colors
    val inSheet = LocalGInSheet.current
    val onLiquid = LocalGOnLiquid.current
    val tint = when {
        isOn -> colors.accentText
        inSheet -> colors.textSecondary
        onLiquid -> colors.ink2
        else -> colors.ink
    }
    Box(Modifier.size(GControlMetrics.touchTarget).clip(CircleShape).background(if (inSheet && isOn) colors.selectedFill else Color.Transparent)
        .clickable(role = Role.Button, onClick = onClick).semantics { contentDescription = title }, contentAlignment = Alignment.Center) {
        if (inSheet || onLiquid) GIcon(icon, size = 17f, color = tint)
        else Box(Modifier.size(38.dp).gFlatLiquidGlass(CircleShape), contentAlignment = Alignment.Center) { GIcon(icon, size = 16f, color = tint) }
    }
}
