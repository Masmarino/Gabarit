package com.masmarino.gabarit

import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.AnimationVector2D
import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.spring
import androidx.compose.foundation.content.consume
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.awaitTouchSlopOrCancellation
import androidx.compose.foundation.gestures.drag
import androidx.compose.foundation.gestures.waitForUpOrCancellation
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.hapticfeedback.HapticFeedback
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.input.pointer.PointerInputScope
import androidx.compose.ui.input.pointer.changedToUp
import androidx.compose.ui.input.pointer.positionChange
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.launch
import kotlinx.coroutines.withTimeoutOrNull

/** Where the bubble rests (`place`: a share of the window, 0 to 1) and what the finger does of it. */
@Stable
class GFloatingBubbleState(place: Offset) {
    var place by mutableStateOf(place)
    var dragging by mutableStateOf(false)
    var near by mutableStateOf(false)

    /** Dropped on the disc: it fades there, and goes back to its place only once unseen. */
    var dropped by mutableStateOf(false)
}

/** The window the bubble moves in, in pixels: `drop`, the disc's middle; `toEdge`: where it rests from a place it is left at. */
class GFloatingArea(val width: Float, val height: Float, val bubble: Float, val top: Float, val bottomInset: Float, val drop: Offset, val toEdge: (Offset) -> Offset)

/** A touch opens; a drag moves the bubble, which rests on a side (`onPlaced`) or is put aside on the disc (`onDrop`). In a `pointerInput`. */
suspend fun PointerInputScope.gFloatingBubbleDrag(
    open: Boolean, onOpenChange: (Boolean) -> Unit, area: GFloatingArea, state: GFloatingBubbleState, position: Animatable<Offset, AnimationVector2D>,
    scope: CoroutineScope, haptic: HapticFeedback, onDrop: () -> Unit, onPlaced: (Offset) -> Unit,
) {
    val maxX = area.width - area.bubble
    val maxY = area.height - area.bottomInset - area.bubble
    val half = Offset(area.bubble / 2, area.bubble / 2)
    awaitEachGesture {
        val down = awaitFirstDown(requireUnconsumed = false)
        if (open) {
            val up = waitForUpOrCancellation()
            if (up != null) { up.consume(); onOpenChange(false) }
            return@awaitEachGesture
        }
        // Past a touch's slop it leaves with the finger at once; held still, it comes off too. Lifted before: a touch.
        var lifted = false
        val start = withTimeoutOrNull(viewConfiguration.longPressTimeoutMillis) {
            awaitTouchSlopOrCancellation(down.id) { change, _ -> change.consume() }.also { if (it == null) lifted = true }
        }
        if (lifted) {
            val end = currentEvent.changes.firstOrNull { it.id == down.id }
            if (end != null && end.changedToUp() && !end.isConsumed) { end.consume(); onOpenChange(true) }
            return@awaitEachGesture
        }
        if (start == null) haptic.performHapticFeedback(HapticFeedbackType.LongPress)
        state.dragging = true
        try {
            val done = start?.let { it.position - down.position } ?: Offset.Zero
            var finger = Offset((position.value.x + done.x).coerceIn(0f, maxX), (position.value.y + done.y).coerceIn(area.top, maxY))
            scope.launch { position.snapTo(finger) }
            val reach = 90.dp.toPx()
            drag(start?.id ?: down.id) { change ->
                // Read before the gesture is consumed (after, it is zero).
                val move = change.positionChange()
                change.consume()
                finger = Offset((finger.x + move.x).coerceIn(0f, maxX), (finger.y + move.y).coerceIn(area.top, maxY))
                val near = (finger + half - area.drop).getDistance() < reach
                if (near != state.near) {
                    state.near = near
                    if (near) haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                    scope.launch { position.animateTo(if (near) area.drop - half else finger, spring(stiffness = Spring.StiffnessMedium)) }
                } else if (!near && !position.isRunning) scope.launch { position.snapTo(finger) }
            }
            if (state.near) {
                state.dropped = true
                onDrop()
            } else {
                val rest = area.toEdge(finger)
                state.place = Offset(rest.x / area.width, rest.y / area.height)
                onPlaced(state.place)
            }
        } finally {
            // Also when the gesture is cut short (the window or the keyboard changes under it): the disc does not stay.
            state.near = false
            state.dragging = false
        }
    }
}
