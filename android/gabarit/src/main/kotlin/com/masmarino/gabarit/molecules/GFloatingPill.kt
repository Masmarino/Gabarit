package com.masmarino.gabarit

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/** A pill of liquid glass over a list ("New messages"): an icon and a few words, in the ink. */
@Composable
fun GFloatingPill(title: String, icon: String, visible: Boolean, modifier: Modifier = Modifier, backdrop: GBackdrop? = null, onClick: () -> Unit) {
    AnimatedVisibility(visible, modifier) {
        Row(Modifier.padding(bottom = 10.dp).heightIn(min = 48.dp).gLiquidGlass(CircleShape, backdrop).clip(CircleShape)
            .clickable(role = Role.Button, onClick = onClick).padding(horizontal = 16.dp),
            verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            GIcon(icon, null, tint = G.colors.ink, modifier = Modifier.size(16.dp))
            Text(title, style = G.type.callout.copy(fontWeight = FontWeight.SemiBold), color = G.colors.ink)
        }
    }
}

/** A bar that floats at the foot of a list, on liquid glass: what was done, and what can be done of it. */
@Composable
fun GActionStrip(text: String, modifier: Modifier = Modifier, backdrop: GBackdrop? = null, gap: Dp = 8.dp, actions: @Composable RowScope.() -> Unit) {
    Row(modifier.navigationBarsPadding().padding(12.dp).gLiquidGlass(RoundedCornerShape(GRadius.full), backdrop, keepGlass = true)
        .padding(horizontal = 18.dp, vertical = 8.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(gap)) {
        Text(text, style = G.type.body, color = G.colors.textPrimary)
        actions()
    }
}
