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
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.unit.dp

/** A round button of a sheet's bar. */
@Composable
fun GSheetBarButton(icon: String, title: String, onClick: () -> Unit) {
    Box(Modifier.size(GControlMetrics.touchTarget).gLiquidGlass(CircleShape, shadow = false, keepGlass = true).clip(CircleShape)
        .clickable(role = Role.Button, onClick = onClick).semantics { contentDescription = title }, contentAlignment = Alignment.Center) {
        GIcon(icon, size = 18f, color = G.colors.ink)
    }
}

/** A round button of a page's bar. `backdrop`: what scrolls under it. */
@Composable
fun GBarButton(icon: String, title: String, isOn: Boolean = false, backdrop: GBackdrop? = null, onClick: () -> Unit) {
    val onLiquid = LocalGOnLiquid.current
    if (LocalGInSheet.current && !isOn && !onLiquid) { GSheetBarButton(icon, title, onClick); return }
    val on = LocalGWords.current.on
    Box(Modifier.size(36.dp).then(if (onLiquid) Modifier else Modifier.gLiquidGlass(CircleShape, backdrop, shadow = false, keepGlass = true)).clip(CircleShape)
        .then(if (isOn) Modifier.background(G.colors.accent.copy(alpha = 0.2f)) else Modifier)
        .clickable(role = Role.Button, onClick = onClick).semantics {
            contentDescription = title
            if (isOn) stateDescription = on
        }, contentAlignment = Alignment.Center) {
        GIcon(icon, size = 18f, color = if (isOn) G.colors.accent else G.colors.ink)
    }
}
