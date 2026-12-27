package com.masmarino.gabarit

import androidx.activity.compose.BackHandler
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.foundation.clickable
import androidx.compose.foundation.content.consume
import androidx.compose.foundation.gestures.detectVerticalDragGestures
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.consumeWindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.statusBars
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.composed
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.input.pointer.util.VelocityTracker
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.launch

private val rise = spring<IntOffset>(dampingRatio = 1f, stiffness = 260f)

/** Pulled down, what it is on closes: past 140, or thrown. */
fun Modifier.gPullToClose(onClose: () -> Unit): Modifier = composed {
    val shift = remember { Animatable(0f) }
    val scope = rememberCoroutineScope()
    val close by rememberUpdatedState(onClose)
    val threshold = with(LocalDensity.current) { 140.dp.toPx() }
    this.graphicsLayer { translationY = shift.value }.pointerInput(Unit) {
        val tracker = VelocityTracker()
        detectVerticalDragGestures(
            onDragStart = { tracker.resetTracking() },
            onDragEnd = {
                val speed = tracker.calculateVelocity().y
                scope.launch {
                    if (shift.value > threshold || speed > 1_500f) close() else shift.animateTo(0f, spring(dampingRatio = 0.8f, stiffness = 400f))
                }
            },
            onDragCancel = { scope.launch { shift.animateTo(0f) } },
        ) { change, dy ->
            tracker.addPosition(change.uptimeMillis, change.position)
            change.consume()
            scope.launch { shift.snapTo((shift.value + dy).coerceAtLeast(0f)) }
        }
    }
}

@Composable
private fun Rising(open: Boolean, onClose: () -> Unit, sheet: @Composable () -> Unit) {
    AnimatedVisibility(open, enter = fadeIn(tween(250)), exit = fadeOut(tween(250))) { GScrim(onClick = onClose) }
    AnimatedVisibility(open, enter = slideInVertically(rise) { it }, exit = slideOutVertically(tween(320)) { it }) { sheet() }
}

/** A sheet almost as tall as the screen, that holds its own navigation (`GNavigationStack`). `backCloses`: false when a page inside takes the back gesture. */
@Composable
fun GFullSheet(open: Boolean, onClose: () -> Unit, backCloses: Boolean = true, content: @Composable () -> Unit) {
    Rising(open, onClose) {
        BackHandler(enabled = backCloses, onBack = onClose)
        Box(Modifier.fillMaxSize().windowInsetsPadding(WindowInsets.statusBars).padding(top = 10.dp).gPullToClose(onClose)
            .clip(gSheetCorners(short = false)).gPageGround().clickable(remember { MutableInteractionSource() }, indication = null) {}) {
            CompositionLocalProvider(LocalGInSheet provides true, content = content)
        }
    }
}

/** A page in a sheet. `onBack`: in place of closing; `fitted`: as short as its content; `wide`: a centred window. */
@Composable
fun GPagedSheet(open: Boolean, onClose: () -> Unit, handle: Boolean = true, fitted: Boolean = false, wide: Boolean = false, onBack: () -> Unit = onClose,
                content: @Composable () -> Unit) {
    Rising(open, onClose) {
        BackHandler(onBack = onBack)
        val height = remember { GSheetHeight() }
        val short = fitted && height.short
        Box(Modifier.fillMaxSize(), contentAlignment = Alignment.BottomCenter) {
            Box((if (wide) Modifier.widthIn(max = 640.dp) else Modifier)
                .windowInsetsPadding(WindowInsets.statusBars).padding(top = 18.dp).gPullToClose(onClose)
                .gSheetMargin(short).then(if (fitted) with(height) { Modifier.fitted() } else Modifier.fillMaxSize())
                .clip(gSheetCorners(short)).gPageGround()
                .consumeWindowInsets(WindowInsets.statusBars)
                .clickable(remember { MutableInteractionSource() }, indication = null) {}) {
                CompositionLocalProvider(LocalGSheetClose provides onClose, LocalGSheetHeight provides height.takeIf { fitted }, LocalGInSheet provides true) {
                    GTitledPage { content() }
                }
                if (handle) GSheetHandle()
            }
        }
    }
}
