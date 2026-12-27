package com.masmarino.gabarit

import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.AnimationVector1D
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.spring
import androidx.compose.foundation.background
import androidx.compose.foundation.content.consume
import androidx.compose.foundation.gestures.detectHorizontalDragGestures
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.launch

private object GReplySwipeMetrics {
    val threshold = 60.dp
    val timeWidth = 64.dp
}

/** A message that slides: right to answer it, left to uncover the times (`reveal`, shared by the page). `mirrored`: ours. */
@Composable
fun GReplySwipe(mirrored: Boolean, reveal: Animatable<Float, AnimationVector1D>?, time: () -> String?, onReply: (() -> Unit)?, modifier: Modifier = Modifier,
                threshold: Dp = GReplySwipeMetrics.threshold, timeWidth: Dp = GReplySwipeMetrics.timeWidth, content: @Composable () -> Unit) {
    val density = LocalDensity.current
    val haptic = LocalHapticFeedback.current
    val scope = rememberCoroutineScope()
    val slide = remember { Animatable(0f) }
    val reply by rememberUpdatedState(onReply)
    val limit = with(density) { threshold.toPx() }
    val room = with(density) { timeWidth.toPx() }
    Box(modifier.fillMaxWidth().pointerInput(Unit) {
        var x = 0f
        detectHorizontalDragGestures(
            onDragStart = { x = 0f },
            onDragEnd = {
                if (slide.value >= limit) reply?.invoke()
                scope.launch { slide.animateTo(0f, spring(dampingRatio = 0.8f, stiffness = 420f)) }
                reveal?.let { scope.launch { it.animateTo(0f, spring(dampingRatio = 0.8f, stiffness = 420f)) } }
            },
            onDragCancel = {
                scope.launch { slide.animateTo(0f) }
                reveal?.let { scope.launch { it.animateTo(0f) } }
            },
        ) { change, dx ->
            change.consume()
            x += dx
            scope.launch {
                if (x > 0) {
                    reveal?.snapTo(0f)
                    if (reply == null) return@launch
                    val next = minOf(x * 0.7f, limit + with(density) { 20.dp.toPx() })
                    if (slide.value < limit && next >= limit) haptic.performHapticFeedback(HapticFeedbackType.GestureThresholdActivate)
                    slide.snapTo(next)
                } else {
                    slide.snapTo(0f)
                    reveal?.snapTo(minOf(-x * 0.6f, room))
                }
            }
        }
    }) {
        val uncovered = reveal?.value ?: 0f
        Box(Modifier.fillMaxWidth().graphicsLayer { translationX = slide.value + if (mirrored) -uncovered else 0f }) { content() }
        val progress = (slide.value / limit).coerceIn(0f, 1f)
        if (progress > 0f) {
            val ready = slide.value >= limit
            val scale by animateFloatAsState(if (ready) 1f else 0.5f + 0.5f * progress, spring(dampingRatio = 0.6f, stiffness = 630f), label = "reply")
            Box(Modifier.align(Alignment.CenterStart).graphicsLayer {
                translationX = slide.value / 2 - 16.dp.toPx()
                scaleX = scale; scaleY = scale
                alpha = progress
            }.size(32.dp).background(if (ready) G.colors.accent else G.colors.hairline, CircleShape), contentAlignment = Alignment.Center) {
                GIcon("arrowshape.turn.up.left", null, tint = if (ready) Color.White else G.colors.textSecondary, modifier = Modifier.size(14.dp))
            }
        }
        if (uncovered > 0f) time()?.let {
            Text(it, style = G.type.caption2, color = G.colors.textDiscret, maxLines = 1,
                modifier = Modifier.align(Alignment.CenterEnd).width(timeWidth - 8.dp).graphicsLayer {
                    translationX = room - uncovered
                    alpha = (uncovered / room).coerceIn(0f, 1f)
                })
        }
    }
}
