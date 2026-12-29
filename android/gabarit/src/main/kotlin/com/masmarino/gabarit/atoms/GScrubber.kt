package com.masmarino.gabarit

import androidx.compose.animation.core.animateDpAsState
import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.detectHorizontalDragGestures
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.semantics.ProgressBarRangeInfo
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.progressBarRangeInfo
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.setProgress
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.unit.dp

/** Where a song is, over its cover's colours: dragging anywhere moves it by as much, a touch alone does not. `state`: the time, in words. */
@Composable
fun GScrubber(value: Float, onValueChange: (Float) -> Unit, range: ClosedFloatingPointRange<Float>, label: String, state: String, modifier: Modifier = Modifier,
              onEditing: (Boolean) -> Unit = {}) {
    val span = (range.endInclusive - range.start).coerceAtLeast(Float.MIN_VALUE)
    val fraction = ((value - range.start) / span).coerceIn(0f, 1f)
    var editing by remember { mutableStateOf(false) }
    val thickness by animateDpAsState(if (editing) 12.dp else 7.dp, label = "scrubber")
    val shape = RoundedCornerShape(GRadius.full)
    // The gestures outlive a composition: they read the latest value and call the latest callbacks.
    val current by rememberUpdatedState(value)
    val change by rememberUpdatedState(onValueChange)
    val edit by rememberUpdatedState(onEditing)
    fun end() { editing = false; edit(false) }
    Box(modifier.fillMaxWidth().height(GControlMetrics.touchTarget)
        .semantics {
            contentDescription = label
            stateDescription = state
            progressBarRangeInfo = ProgressBarRangeInfo(value.coerceIn(range), range)
            setProgress { target -> edit(true); change(target.coerceIn(range)); edit(false); true }
        }
        .pointerInput(range) {
            var start = 0f
            var moved = 0f
            detectHorizontalDragGestures(onDragStart = { start = current; moved = 0f; editing = true; edit(true) }, onDragEnd = ::end, onDragCancel = ::end) { _, by ->
                moved += by
                change((start + moved / size.width.coerceAtLeast(1) * span).coerceIn(range))
            }
        }, contentAlignment = Alignment.CenterStart) {
        Box(Modifier.fillMaxWidth().height(thickness).clip(shape).background(Color.White.copy(alpha = if (editing) 0.3f else 0.22f))) {
            Box(Modifier.fillMaxWidth(fraction).fillMaxHeight().background(Color.White.copy(alpha = if (editing) 1f else 0.72f), shape))
        }
    }
}
