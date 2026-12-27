package com.masmarino.gabarit

import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.tween
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.content.consume
import androidx.compose.foundation.gestures.detectHorizontalDragGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.input.pointer.util.VelocityTracker
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.semantics.CustomAccessibilityAction
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.customActions
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.zIndex
import kotlin.math.abs
import kotlinx.coroutines.launch

/** Pictures one leafs through. `mirrored`: fanned out to the other side (one's own message). */
@OptIn(ExperimentalFoundationApi::class)
@Composable
fun GPhotoStack(count: Int, index: Int, onIndexChange: (Int) -> Unit, itemKey: (Int) -> Any, openLabel: String, nextTitle: String, previousTitle: String,
                onOpen: () -> Unit, onLongClick: () -> Unit, modifier: Modifier = Modifier, mirrored: Boolean = false, photo: @Composable (Int, Modifier) -> Unit) {
    val scope = rememberCoroutineScope()
    val drag = remember { Animatable(0f) }
    val density = LocalDensity.current.density
    val width = 220f * density
    val side = if (mirrored) 1f else -1f
    val tilts = floatArrayOf(8f, -7f, 14f)
    val haptic = LocalHapticFeedback.current
    val current by rememberUpdatedState(index)
    val change by rememberUpdatedState(onIndexChange)
    fun drop(speed: Float) {
        val aim = drag.value + speed * 0.18f
        scope.launch {
            if (abs(aim) < width * 0.3f) {
                drag.animateTo(0f, spring(dampingRatio = 0.62f, stiffness = 300f))
            } else {
                val left = aim < 0
                drag.animateTo(if (left) -width * 1.2f else width * 1.2f, tween(140))
                change(if (left) (current + 1) % count else (current - 1 + count) % count)
                haptic.performHapticFeedback(HapticFeedbackType.SegmentTick)
                drag.snapTo(0f)
            }
        }
    }
    Column(modifier, horizontalAlignment = if (mirrored) Alignment.End else Alignment.Start, verticalArrangement = Arrangement.spacedBy(6.dp)) {
        Box(Modifier.padding(horizontal = 30.dp, vertical = 18.dp).size(220.dp, 290.dp)
            .pointerInput(count) {
                val tracker = VelocityTracker()
                detectHorizontalDragGestures(
                    onDragStart = { tracker.resetTracking() },
                    onDragEnd = { drop(tracker.calculateVelocity().x) },
                    onDragCancel = { drop(0f) },
                ) { event, delta ->
                    event.consume()
                    tracker.addPosition(event.uptimeMillis, event.position)
                    scope.launch { drag.snapTo(drag.value + delta) }
                }
            }
            .semantics {
                customActions = listOf(
                    CustomAccessibilityAction(nextTitle) { change((current + 1) % count); true },
                    CustomAccessibilityAction(previousTitle) { change((current - 1 + count) % count); true },
                )
            }
            .combinedClickable(onClick = onOpen, onClickLabel = openLabel, onLongClick = onLongClick)) {
            for (position in 0 until count) {
                val rank = (position - index + count) % count
                if (rank > 3) continue
                key(itemKey(position)) {
                    val front = rank == 0
                    val place by animateFloatAsState(rank.toFloat(), label = "stack")
                    val ahead = (abs(drag.value) / (width * 0.7f)).coerceAtMost(1f)
                    val depth = if (front) 0f else (place - ahead).coerceAtLeast(0f)
                    val near = depth.toInt().coerceAtMost(3)
                    fun angle(d: Int) = if (d == 0) 0f else tilts[d.coerceAtMost(3) - 1]
                    val tilt = (angle(near) + (angle((near + 1).coerceAtMost(3)) - angle(near)) * (depth - near)) * side
                    Box(Modifier.zIndex((count - rank).toFloat()).fillMaxSize()
                        .graphicsLayer {
                            val s = 1f - depth.coerceAtMost(3f) * 0.04f
                            scaleX = s
                            scaleY = s
                            rotationZ = if (front) drag.value / density / 16f else tilt
                            translationX = if (front) drag.value else depth.coerceAtMost(3f) * 9f * density * side
                            translationY = if (front) -abs(drag.value) * 0.06f else depth.coerceAtMost(3f) * 3f * density
                            shadowElevation = 6f * density
                            shape = RoundedCornerShape(18.dp)
                            clip = true
                        }
                        .background(G.colors.track)) {
                        photo(position, Modifier.fillMaxSize())
                        if (depth > 0f) Box(Modifier.fillMaxSize().background(Color.Black.copy(alpha = 0.05f * depth.coerceAtMost(3f))))
                        Box(Modifier.fillMaxSize().border(2.dp, Color.White.copy(alpha = 0.6f), RoundedCornerShape(18.dp)))
                    }
                }
            }
            Text("$count", style = G.type.caption.copy(fontWeight = FontWeight.Bold), color = G.colors.onPrimary,
                modifier = Modifier.zIndex(count + 1f).align(Alignment.BottomEnd).offset(8.dp, 8.dp).defaultMinSize(minWidth = 26.dp, minHeight = 26.dp)
                    .background(G.colors.primary, CircleShape).border(2.dp, Color.White, CircleShape).padding(horizontal = 8.dp, vertical = 4.dp)
                    .clearAndSetSemantics { })
        }
        GPageDots(count, index, Modifier.padding(horizontal = 30.dp).width(220.dp))
    }
}
