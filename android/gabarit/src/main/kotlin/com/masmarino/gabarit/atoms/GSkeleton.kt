package com.masmarino.gabarit

import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

@Composable
fun GSkeleton(modifier: Modifier = Modifier, height: Dp = 20.dp, cornerRadius: Dp = GRadius.md) {
    val colors = G.colors
    val still = gReduceMotion()
    val shape = RoundedCornerShape(cornerRadius)
    val phase = if (still) null else rememberInfiniteTransition(label = "skeleton")
        .animateFloat(1f, -1f, infiniteRepeatable(tween(1400, easing = LinearEasing)), label = "skeleton")
    val shimmer = colors.surface.copy(alpha = 0.6f)
    Box(modifier.fillMaxWidth().height(height).clip(shape).background(colors.track).clearAndSetSemantics {}
        .then(if (phase == null) Modifier else Modifier.drawWithContent {
            drawContent()
            val band = size.width * 0.6f
            val x = phase.value * size.width * 1.4f
            drawRect(Brush.horizontalGradient(listOf(Color.Transparent, shimmer, Color.Transparent), startX = x, endX = x + band))
        }))
}
