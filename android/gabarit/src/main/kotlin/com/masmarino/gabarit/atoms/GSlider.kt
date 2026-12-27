package com.masmarino.gabarit

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.gestures.detectHorizontalDragGestures
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.ProgressBarRangeInfo
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.progressBarRangeInfo
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.setProgress
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.unit.dp
import kotlin.math.roundToInt

/** A slider. `label`: its name for screen readers; `format`: how they say its value, a percentage by default. */
@Composable
fun GSlider(value: Float, onValueChange: (Float) -> Unit, modifier: Modifier = Modifier, range: ClosedFloatingPointRange<Float> = 0f..1f,
            step: Float? = null, label: String? = null, format: ((Float) -> String)? = null, enabled: Boolean = true,
            onValueChangeFinished: (() -> Unit)? = null) {
    val colors = G.colors
    val span = range.endInclusive - range.start
    val fraction = if (span > 0) ((value - range.start) / span).coerceIn(0f, 1f) else 0f
    val preview = LocalGPressedPreview.current
    var dragging by remember { mutableStateOf(preview) }
    val still = gReduceMotion()
    // The gestures outlive a composition: they call the latest callbacks, not those of the first one.
    val change by rememberUpdatedState(onValueChange)
    val finished by rememberUpdatedState(onValueChangeFinished)
    fun set(f: Float) {
        var next = range.start + f.coerceIn(0f, 1f) * span
        if (step != null && step > 0) next = range.start + ((next - range.start) / step).roundToInt() * step
        change(next.coerceIn(range.start, range.endInclusive))
    }
    val knob = 24.dp
    BoxWithConstraints(
        modifier.fillMaxWidth().widthIn(min = 120.dp).height(GControlMetrics.touchTarget).alpha(if (enabled) 1f else GOpacity.disabled)
            .semantics {
                if (label != null) contentDescription = label
                stateDescription = format?.invoke(value) ?: "${(fraction * 100).roundToInt()} %"
                progressBarRangeInfo = ProgressBarRangeInfo(value, range, if (step != null && step > 0) (span / step).roundToInt() - 1 else 0)
                if (enabled) setProgress { target -> change(target.coerceIn(range.start, range.endInclusive)); finished?.invoke(); true }
            },
        contentAlignment = Alignment.CenterStart,
    ) {
        val run = maxWidth - knob
        val width = with(LocalDensity.current) { run.toPx().coerceAtLeast(1f) }
        val half = with(LocalDensity.current) { (knob / 2).toPx() }
        Box(Modifier.fillMaxWidth().fillMaxHeight()
            .then(if (enabled) Modifier.pointerInput(range, step, width) {
                detectTapGestures { set((it.x - half) / width); finished?.invoke() }
            }.pointerInput(range, step, width) {
                detectHorizontalDragGestures(onDragStart = { dragging = true; set((it.x - half) / width) },
                    onDragEnd = { dragging = false; finished?.invoke() }, onDragCancel = { dragging = false; finished?.invoke() }) { moved, _ ->
                    set((moved.position.x - half) / width)
                }
            } else Modifier),
            contentAlignment = Alignment.CenterStart) {
            Box(Modifier.padding(horizontal = knob / 2).fillMaxWidth().height(4.dp).background(colors.track, CircleShape))
            Box(Modifier.padding(start = knob / 2).width(run * fraction).height(4.dp).clip(CircleShape).background(colors.accent))
            if (dragging) {
                Box(Modifier.offset(x = run * fraction).size(knob)
                    .graphicsLayer { if (!still) { scaleX = 1.3f; scaleY = 1.3f } }
                    .gFlatLens(CircleShape))
            } else Box(Modifier.offset(x = run * fraction).size(knob).shadow(1.5.dp, CircleShape)
                .background(Color.White, CircleShape).border(1.dp, colors.border.copy(alpha = 0.5f), CircleShape))
        }
    }
}
