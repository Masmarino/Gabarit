package com.masmarino.gabarit

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.flow.merge

/** A bar of tools above the keyboard, on glass, that scrolls sideways. */
@Composable
fun GToolbar(modifier: Modifier = Modifier, content: @Composable RowScope.() -> Unit) {
    // On a phone, a capsule of liquid glass like the buttons around it; a card elsewhere.
    val ground = if (gRealGlass()) Modifier.gLiquidGlass(CircleShape, keepGlass = true).clip(CircleShape) else Modifier.gGlassCard(RoundedCornerShape(12.dp))
    Row(modifier.fillMaxWidth().padding(horizontal = 12.dp, vertical = 6.dp).then(ground).horizontalScroll(rememberScrollState())
        .padding(horizontal = 6.dp, vertical = 2.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(2.dp), content = content)
}

/** A tool of a `GToolbar`: an `icon`, or a `letter` in its `letterStyle`. `on`: said with `onDescription`. */
@Composable
fun GToolButton(description: String, modifier: Modifier = Modifier, icon: String? = null, letter: String? = null, letterStyle: TextStyle = TextStyle.Default,
                enabled: Boolean = true, on: Boolean = false, onDescription: String = "", onClick: () -> Unit) {
    val colors = G.colors
    val tint = if (!enabled) colors.textDiscret else if (on) colors.accentText else colors.textPrimary
    Box(modifier.size(GControlMetrics.touchTarget).clip(CircleShape).background(if (on) colors.accent.copy(alpha = 0.2f) else Color.Transparent)
        .clickable(enabled = enabled, role = Role.Button, onClick = onClick)
        .clearAndSetSemantics {
            contentDescription = description; role = Role.Button
            if (on) stateDescription = onDescription
        }, contentAlignment = Alignment.Center) {
        if (icon != null) GIcon(icon, null, tint = tint, modifier = Modifier.size(20.dp))
        else Text(letter ?: "", style = G.type.headline.copy(fontWeight = FontWeight.Medium).merge(letterStyle), color = tint)
    }
}
