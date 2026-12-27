package com.masmarino.gabarit

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.scaleIn
import androidx.compose.animation.scaleOut
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import kotlin.math.roundToInt

val GFloatingBubbleSize = 58.dp

@Composable
internal fun Modifier.gFloatingGlass(shape: Shape, pressed: Boolean = false): Modifier {
    val dark = G.backgroundOpaque.luminance() < 0.5f
    val tint = Color.White.copy(alpha = if (dark) (if (pressed) 0.22f else 0.12f) else (if (pressed) 0.7f else 0.45f))
    return this.clip(shape).background(tint)
        .background(Brush.verticalGradient(listOf(Color.White.copy(alpha = if (dark) 0.18f else 0.55f), Color.Transparent, Color.White.copy(alpha = 0.06f))))
        .gGlassLight(shape)
}

/** The assistant's disc, over the page. `waiting`: a dot when an answer waits. */
@Composable
fun GFloatingBubble(glow: Color, modifier: Modifier = Modifier, size: Dp = GFloatingBubbleSize, waiting: Boolean = false, dotColor: Color = glow,
                    content: @Composable BoxScope.() -> Unit) {
    Box(modifier.size(size)) {
        Box(Modifier.size(size).shadow(10.dp, CircleShape, ambientColor = glow.copy(alpha = 0.35f), spotColor = glow.copy(alpha = 0.35f)).gFloatingGlass(CircleShape)
            .background(Brush.radialGradient(listOf(glow.copy(alpha = 0.22f), Color.Transparent)), CircleShape), contentAlignment = Alignment.Center, content = content)
        if (waiting) Box(Modifier.align(Alignment.TopEnd).size(16.dp).shadow(6.dp, CircleShape, ambientColor = dotColor, spotColor = dotColor)
            .background(dotColor, CircleShape).border(2.dp, Color.White.copy(alpha = 0.9f), CircleShape))
    }
}

/** Where one drops the bubble to put it aside, shown while it moves; larger once it holds the bubble (`near`). `center`: in pixels. */
@Composable
fun GDropDisc(visible: Boolean, near: Boolean, center: Offset, title: String, icon: String = "xmark") {
    val half = with(LocalDensity.current) { 32.dp.toPx() }
    AnimatedVisibility(visible, enter = fadeIn(tween(150)) + scaleIn(initialScale = 0.6f), exit = fadeOut(tween(150)) + scaleOut(targetScale = 0.6f),
        modifier = Modifier.offset { IntOffset((center.x - half).roundToInt(), (center.y - half).roundToInt()) }) {
        val grown by animateFloatAsState(if (near) 1.3f else 1f, label = "drop")
        Box(Modifier.size(64.dp).graphicsLayer { scaleX = grown; scaleY = grown }.gFloatingGlass(CircleShape, pressed = near), contentAlignment = Alignment.Center) {
            GIcon(icon, title, tint = G.colors.ink, modifier = Modifier.size(28.dp))
        }
    }
}
