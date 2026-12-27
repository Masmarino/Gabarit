package com.masmarino.gabarit

import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.spring
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.content.consume
import androidx.compose.foundation.gestures.detectHorizontalDragGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.compositeOver
import androidx.compose.ui.graphics.drawscope.clipRect
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.input.pointer.util.VelocityTracker
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import kotlin.math.roundToInt
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.launch

/** A button a `GSwipeRow` uncovers: a white icon and a word on a plain colour. */
@Composable
fun GSwipeAction(title: String, icon: String, color: Color, modifier: Modifier = Modifier, onClick: () -> Unit) {
    Column(modifier.width(84.dp).fillMaxHeight().background(color).clickable(role = Role.Button, onClick = onClick),
        horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.Center) {
        GIcon(icon, null, tint = Color.White, modifier = Modifier.size(22.dp))
        Text(title, style = G.type.caption2.copy(fontWeight = FontWeight.SemiBold), color = Color.White, maxLines = 1)
    }
}

/** A row that slides over its actions. `bare`: no ground of its own; `content` gets `tap`, which closes an open row first. */
@Composable
fun GSwipeRow(key: Any, open: Boolean, onOpenChange: (Boolean) -> Unit, onFullSwipe: () -> Unit, leading: @Composable RowScope.() -> Unit,
              trailing: @Composable RowScope.() -> Unit, modifier: Modifier = Modifier, bare: Boolean = false, scope: CoroutineScope = rememberCoroutineScope(),
              content: @Composable BoxScope.(tap: (() -> Unit) -> Unit) -> Unit) {
    val haptic = LocalHapticFeedback.current
    val button = with(LocalDensity.current) { 84.dp.toPx() }
    val full = button * 2 + with(LocalDensity.current) { 110.dp.toPx() }
    val shift = remember { Animatable(0f) }
    val change by rememberUpdatedState(onOpenChange)
    val finish by rememberUpdatedState(onFullSwipe)
    LaunchedEffect(open) { if (!open && shift.value != 0f) shift.animateTo(0f) }
    // The surface made opaque: the actions under it are never seen through a translucent theme.
    val ground = G.surfaceOpaque.compositeOver(G.backgroundOpaque).compositeOver(G.colors.background).let { if (it.alpha < 1f) it.compositeOver(Color.Black) else it }
    Box(modifier.fillMaxWidth().height(IntrinsicSize.Min)) {
        if (shift.value != 0f) Row(Modifier.matchParentSize().then(if (!bare) Modifier else Modifier.drawWithContent {
            val d = shift.value
            if (d > 0f) clipRect(right = d) { this@drawWithContent.drawContent() }
            else clipRect(left = size.width + d) { this@drawWithContent.drawContent() }
        })) {
            leading()
            Spacer(Modifier.weight(1f))
            trailing()
        }
        Box(
            Modifier.fillMaxWidth().offset { IntOffset(shift.value.roundToInt(), 0) }.then(if (bare) Modifier else Modifier.background(ground))
                .pointerInput(key) {
                    var past = false
                    val tracker = VelocityTracker()
                    var travelled = 0f
                    val settle = spring<Float>(dampingRatio = 0.72f, stiffness = Spring.StiffnessMediumLow)
                    detectHorizontalDragGestures(
                        onDragStart = { tracker.resetTracking(); travelled = 0f; change(true) },
                        onDragEnd = {
                            val end = shift.value
                            val speed = tracker.calculateVelocity().x
                            val aim = end + speed * 0.15f
                            past = false
                            scope.launch {
                                when {
                                    end < -full -> { shift.animateTo(0f, settle, speed); finish() }
                                    aim > button / 2 && end > 0f -> shift.animateTo(button, settle, speed)
                                    aim < -button && end < 0f -> shift.animateTo(-button * 2, settle, speed)
                                    else -> { shift.animateTo(0f, settle, speed); change(false) }
                                }
                            }
                        },
                        onDragCancel = { scope.launch { shift.animateTo(0f, settle) } },
                    ) { event, delta ->
                        // The row moves under the finger: its speed is read on the way travelled, not on the place in the row.
                        travelled += delta
                        tracker.addPosition(event.uptimeMillis, Offset(travelled, 0f))
                        event.consume()
                        val next = (shift.value + delta).coerceIn(-full - button, button * 1.3f)
                        if ((next < -full) != past) {
                            past = next < -full
                            haptic.performHapticFeedback(HapticFeedbackType.LongPress)
                        }
                        scope.launch { shift.snapTo(next) }
                    }
                },
        ) {
            content { otherwise -> if (shift.value != 0f) { scope.launch { shift.animateTo(0f) }; onOpenChange(false) } else otherwise() }
        }
    }
}
