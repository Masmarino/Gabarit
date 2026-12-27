package com.masmarino.gabarit

import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.scaleIn
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.TransformOrigin
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.layout.layout
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import kotlin.math.roundToInt
import kotlinx.coroutines.delay

/** What the bubble says, beside it, on the side where there is room. `position`: the bubble's corner, `bubble`: its side, both in pixels. */
@Composable
fun GSpeechBubble(text: String?, position: () -> Offset, bubble: Float) {
    if (text == null) return
    val gap = with(LocalDensity.current) { 10.dp.roundToPx() }
    Box(Modifier.fillMaxSize().layout { measurable, constraints ->
        val width = constraints.maxWidth
        val p = measurable.measure(constraints.copy(minWidth = 0, minHeight = 0, maxWidth = (width * 0.62f).roundToInt()))
        layout(width, constraints.maxHeight) {
            val at = position()
            val x = if (at.x + bubble / 2 > width / 2f) at.x.roundToInt() - p.width - gap else (at.x + bubble).roundToInt() + gap
            p.place(x, (at.y + bubble / 2 - p.height / 2f).roundToInt())
        }
    }) {
        AnimatedContent(text, label = "speech", transitionSpec = {
            (fadeIn(tween(180)) + scaleIn(spring(dampingRatio = 0.6f), initialScale = 0.7f)).togetherWith(fadeOut(tween(120)))
        }) { said ->
            Text(said, style = G.type.body, color = G.colors.textPrimary,
                modifier = Modifier.shadow(8.dp, RoundedCornerShape(16.dp)).gFloatingGlass(RoundedCornerShape(16.dp))
                    .background(G.colors.surface.copy(alpha = 0.75f)).padding(horizontal = 14.dp, vertical = 10.dp))
        }
    }
}

/** A word that springs from the character in droplets, then floats beside it; on a glass tinted with `tint`. */
@Composable
fun GDropletBubble(text: String, tint: Color, modifier: Modifier = Modifier, onClick: () -> Unit) {
    var step by remember { mutableIntStateOf(0) }
    LaunchedEffect(Unit) { step = 1; delay(90); step = 2; delay(90); step = 3 }
    val bounce = spring<Float>(dampingRatio = 0.6f, stiffness = Spring.StiffnessMedium)
    val small by animateFloatAsState(if (step >= 1) 1f else 0.1f, bounce, label = "droplet")
    val middle by animateFloatAsState(if (step >= 2) 1f else 0.1f, bounce, label = "droplet")
    val open by animateFloatAsState(if (step >= 3) 1f else 0f, spring(dampingRatio = 0.62f, stiffness = Spring.StiffnessMediumLow), label = "bubble")
    val sway by rememberInfiniteTransition(label = "sway").animateFloat(-1f, 1f, infiniteRepeatable(tween(1700), RepeatMode.Reverse), label = "sway")
    Row(modifier.graphicsLayer { translationY = sway * 2.5f * density; rotationZ = sway * 0.8f }
        .clickable(remember { MutableInteractionSource() }, indication = null, onClick = onClick),
        verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(4.dp)) {
        Box(Modifier.offset(y = 10.dp).size(8.dp).graphicsLayer { scaleX = small; scaleY = small; alpha = small }.gGlassCard(CircleShape, tint = tint))
        Box(Modifier.offset(y = 5.dp).size(13.dp).graphicsLayer { scaleX = middle; scaleY = middle; alpha = middle }.gGlassCard(CircleShape, tint = tint))
        Text(text, style = G.type.subheadline.copy(fontWeight = FontWeight.SemiBold), color = G.colors.textPrimary,
            modifier = Modifier.graphicsLayer {
                scaleX = 0.55f + 0.45f * open; scaleY = 0.55f + 0.45f * open; alpha = open.coerceIn(0f, 1f)
                translationX = -12f * density * (1 - open); transformOrigin = TransformOrigin(0f, 0.5f)
            }.gGlassCard(RoundedCornerShape(12.dp), tint = tint).padding(horizontal = 18.dp, vertical = 12.dp))
    }
}
