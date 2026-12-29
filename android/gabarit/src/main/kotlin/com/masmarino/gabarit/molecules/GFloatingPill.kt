package com.masmarino.gabarit

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.Crossfade
import androidx.compose.animation.EnterTransition
import androidx.compose.animation.ExitTransition
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.animateDpAsState
import androidx.compose.animation.core.snap
import androidx.compose.animation.core.tween
import androidx.compose.animation.expandHorizontally
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.scaleIn
import androidx.compose.animation.scaleOut
import androidx.compose.animation.shrinkHorizontally
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/**
 * A pill of liquid glass over a list. `compact`: a disc with only its icon ("back to the last message"), which stretches
 * into the pill and its words, on the accent, when there is something to say ("New messages").
 */
@Composable
fun GFloatingPill(title: String, icon: String, visible: Boolean, modifier: Modifier = Modifier, backdrop: GBackdrop? = null,
                  compact: Boolean = false, compactTitle: String = title, compactIcon: String = "chevron.down.2", onClick: () -> Unit) {
    val still = gReduceMotion()
    // The pill that leaves keeps the face it had.
    val kept = remember { mutableStateOf(compact) }
    if (visible) kept.value = compact
    val small = kept.value
    AnimatedVisibility(visible, modifier, enter = fadeIn() + scaleIn(initialScale = 0.8f), exit = fadeOut() + scaleOut(targetScale = 0.8f)) {
        val side by animateDpAsState(if (small) 14.dp else 16.dp, if (still) snap() else GMotion.shared(), label = "side")
        val colour = if (still) snap() else tween<Color>(180)
        val ground by animateColorAsState(if (small) G.colors.accent.copy(alpha = 0f) else G.colors.accent, colour, label = "ground")
        val ink by animateColorAsState(if (small) G.colors.ink else G.onAccent, colour, label = "ink")
        Row(Modifier.padding(bottom = 10.dp).heightIn(min = 48.dp).widthIn(min = 48.dp).gLiquidGlass(CircleShape, backdrop).clip(CircleShape).background(ground)
            .clickable(role = Role.Button, onClickLabel = if (small) compactTitle else null, onClick = onClick).padding(horizontal = side),
            verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.Center) {
            Crossfade(small, animationSpec = if (still) snap() else tween(180), label = "icon") {
                GIcon(if (it) compactIcon else icon, if (small && it) compactTitle else null, tint = ink, modifier = Modifier.size(20.dp).padding(2.dp))
            }
            AnimatedVisibility(!small, enter = if (still) EnterTransition.None else fadeIn() + expandHorizontally(GMotion.shared(), Alignment.Start),
                exit = if (still) ExitTransition.None else fadeOut() + shrinkHorizontally(GMotion.shared(), Alignment.Start)) {
                Text(title, Modifier.padding(start = 6.dp), style = G.type.callout.copy(fontWeight = FontWeight.SemiBold), color = ink,
                    maxLines = 1, softWrap = false)
            }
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
