package com.masmarino.gabarit

import androidx.compose.foundation.background
import androidx.compose.foundation.content.consume
import androidx.compose.foundation.gestures.detectDragGesturesAfterLongPress
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.semantics.CustomAccessibilityAction
import androidx.compose.ui.semantics.customActions
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.compose.ui.zIndex

/** `list` with the element at `from` moved to `to` (the others slide by one); the same list if either is not in it. */
fun <T> gMoved(list: List<T>, from: Int, to: Int): List<T> {
    if (from == to || from !in list.indices || to !in list.indices) return list
    return list.toMutableList().apply { add(to, removeAt(from)) }
}

/** Rows to put in order by a long press. `onMove`: the order at each step, held by the caller; `onDrop`: the last one. */
@Composable
fun <T : Any> GReorderableColumn(order: List<T>, name: (T) -> String, upTitle: (String) -> String, downTitle: (String) -> String,
                                 onMove: (List<T>) -> Unit, row: @Composable (T) -> Unit, onDrop: (List<T>) -> Unit) {
    val haptic = LocalHapticFeedback.current
    var held by remember { mutableStateOf<T?>(null) }
    var shift by remember { mutableFloatStateOf(0f) }
    val heights = remember { mutableStateMapOf<T, Int>() }
    val move by rememberUpdatedState(onMove)
    val drop by rememberUpdatedState(onDrop)
    // The order the gesture reads and writes: the screen is not always composed again between two of its steps.
    val current = remember(order) { mutableStateOf(order) }
    val latest by rememberUpdatedState(current)
    fun set(list: List<T>) { latest.value = list; move(list) }
    fun release() { held = null; shift = 0f; drop(latest.value) }
    fun step(item: T, by: Int) {
        val i = latest.value.indexOf(item)
        set(gMoved(latest.value, i, i + by))
        drop(latest.value)
    }
    order.forEachIndexed { index, item ->
        key(item) {
            val inHand = held == item
            DisposableEffect(item) { onDispose { if (held == item) { held = null; shift = 0f } } }
            val named = name(item)
            Box(Modifier.fillMaxWidth()
                .zIndex(if (inHand) 1f else 0f)
                .onSizeChanged { heights[item] = it.height }
                .graphicsLayer {
                    translationY = if (inHand) shift else 0f
                    shadowElevation = if (inHand) 8.dp.toPx() else 0f
                }
                .background(if (inHand) G.surfaceOpaque else Color.Transparent)
                .semantics {
                    customActions = listOfNotNull(
                        CustomAccessibilityAction(upTitle(named)) { step(item, -1); true }.takeIf { index > 0 },
                        CustomAccessibilityAction(downTitle(named)) { step(item, 1); true }.takeIf { index < order.size - 1 },
                    )
                }
                .pointerInput(item) {
                    detectDragGesturesAfterLongPress(
                        onDragStart = { haptic.performHapticFeedback(HapticFeedbackType.LongPress); held = item; shift = 0f },
                        onDragEnd = { release() },
                        onDragCancel = { release() },
                    ) { change, delta ->
                        change.consume()
                        shift += delta.y
                        val list = latest.value
                        val i = list.indexOf(item)
                        if (i < 0) return@detectDragGesturesAfterLongPress
                        if (shift > 0 && i < list.size - 1) {
                            val h = heights[list[i + 1]] ?: return@detectDragGesturesAfterLongPress
                            if (shift > h / 2f) { set(gMoved(list, i, i + 1)); shift -= h }
                        } else if (shift < 0 && i > 0) {
                            val h = heights[list[i - 1]] ?: return@detectDragGesturesAfterLongPress
                            if (-shift > h / 2f) { set(gMoved(list, i, i - 1)); shift += h }
                        }
                    }
                }) { row(item) }
        }
    }
}
