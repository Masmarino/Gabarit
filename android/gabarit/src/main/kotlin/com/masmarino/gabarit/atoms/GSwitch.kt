package com.masmarino.gabarit

import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.animateDpAsState
import androidx.compose.animation.core.snap
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.unit.dp

/** A switch's track and knob. `pressed`: its row is held down, the knob stretches into a lens. */
@Composable
fun GSwitch(isOn: Boolean, modifier: Modifier = Modifier, pressed: Boolean = false) {
    val colors = G.colors
    val still = gReduceMotion()
    val track by animateColorAsState(if (isOn) colors.accent else colors.track, if (still) snap() else GMotion.quick(), label = "switch")
    val knob by animateDpAsState(if (isOn) 20.dp else 2.dp, if (still) snap() else GMotion.bouncy(), label = "switch")
    val shape = RoundedCornerShape(GRadius.full)
    val glow = rememberGPressGlow(pressed, grow = false)
    val lens = (glow.light / GGlassValues.controlPressLight).coerceIn(0f, 1f)
    Box(
        modifier.size(width = 46.dp, height = 28.dp)
            .clip(shape).background(track, shape)
            .then(if (isOn) Modifier else Modifier.border(1.dp, colors.border.copy(alpha = 0.35f), shape))
            .clearAndSetSemantics {},
    ) {
        val stretch = if (pressed && !still) 4.dp else 0.dp
        if (lens > 0f) {
            Box(Modifier.offset(x = if (isOn) knob - stretch else knob, y = 2.dp).size(width = 24.dp + stretch, height = 24.dp)
                .graphicsLayer { val s = 1f + 0.12f * lens; scaleX = s; scaleY = s }
                .gFlatLens(shape))
        } else {
            Box(Modifier.offset(x = if (isOn) knob - stretch else knob, y = 2.dp).size(width = 24.dp + stretch, height = 24.dp).shadow(1.5.dp, shape)
                .background(Brush.verticalGradient(listOf(Color.White, Color(0xFFEDEDED))), shape))
        }
    }
}
