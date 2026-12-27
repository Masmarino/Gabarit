package com.masmarino.gabarit

import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.TransformOrigin
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.max
import kotlin.math.sin

/** Someone is writing: their `avatar`, and three dots that wave in a bubble; it pops from its corner. `label`: said by screen readers. */
@Composable
fun GTypingBubble(label: String, modifier: Modifier = Modifier, avatar: @Composable () -> Unit) {
    val shown = remember { Animatable(0f) }
    LaunchedEffect(Unit) { shown.animateTo(1f, spring(dampingRatio = 0.7f, stiffness = 380f)) }
    val phase by rememberInfiniteTransition(label = "typing").animateFloat(0f, (2 * Math.PI).toFloat(),
        infiniteRepeatable(tween(1200, easing = LinearEasing)), label = "phase")
    Row(modifier.graphicsLayer {
        val e = 0.6f + 0.4f * shown.value
        scaleX = e; scaleY = e
        alpha = shown.value.coerceIn(0f, 1f)
        transformOrigin = TransformOrigin(0f, 1f)
    }.semantics(mergeDescendants = true) { contentDescription = label },
        verticalAlignment = Alignment.Bottom, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
        avatar()
        Row(Modifier.gGlassCard(RoundedCornerShape(GRadius.lg)).padding(horizontal = 12.dp, vertical = 10.dp),
            horizontalArrangement = Arrangement.spacedBy(4.dp)) {
            repeat(3) { index ->
                Box(Modifier.graphicsLayer {
                    val v = kotlin.math.max(0f, kotlin.math.sin(phase - index * 0.9f))
                    alpha = 0.35f + 0.65f * v
                    translationY = -2.dp.toPx() * v
                }.size(7.dp).background(G.colors.textSecondary, CircleShape))
            }
        }
    }
}
