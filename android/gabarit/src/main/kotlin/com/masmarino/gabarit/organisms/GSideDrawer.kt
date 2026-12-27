package com.masmarino.gabarit

import androidx.activity.compose.BackHandler
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.snap
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectHorizontalDragGestures
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.dismiss
import androidx.compose.ui.semantics.paneTitle
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import kotlin.math.roundToInt

/** A drawer that slides in over the page, out of screen readers' reach while closed. */
@Composable
fun GSideDrawer(open: Boolean, onOpenChange: (Boolean) -> Unit, modifier: Modifier = Modifier, closeTitle: String = LocalGWords.current.close,
                drawer: @Composable ColumnScope.() -> Unit, content: @Composable () -> Unit) {
    val still = gReduceMotion()
    var dragged by remember { mutableStateOf<Float?>(null) }
    BoxWithConstraints(modifier.fillMaxSize()) {
        val width = minOf(maxWidth * 0.85f, 340.dp)
        val widthPx = with(LocalDensity.current) { width.toPx() }
        val target = if (open) 0f else -widthPx
        val animated by animateFloatAsState(target, if (still) snap() else GMotion.pane(), label = "drawer")
        val offset = dragged ?: animated
        val progress = ((offset + widthPx) / widthPx).coerceIn(0f, 1f)
        content()
        if (open) BackHandler { onOpenChange(false) }
        if (progress > 0f) {
            Box(Modifier.fillMaxSize().background(Color.Black.copy(alpha = 0.35f * progress))
                .clickable(interactionSource = remember { MutableInteractionSource() }, indication = null) { onOpenChange(false) }
                .clearAndSetSemantics {})
            Column(Modifier.width(width).fillMaxHeight().offset { IntOffset(offset.roundToInt(), 0) }
                .gGlass(GGlassDensity.Thick, RoundedCornerShape(topEnd = GRadius.glass, bottomEnd = GRadius.glass))
                .pointerInput(widthPx) {
                    detectHorizontalDragGestures(
                        onDragEnd = {
                            val end = dragged ?: 0f
                            dragged = null
                            if (end < -widthPx * 0.3f) onOpenChange(false)
                        },
                        onDragCancel = { dragged = null },
                    ) { _, amount -> dragged = ((dragged ?: 0f) + amount).coerceIn(-widthPx, 0f) }
                }
                .semantics { paneTitle = closeTitle; dismiss { onOpenChange(false); true } },
                content = drawer)
        }
        if (!open) {
            Box(Modifier.width(18.dp).fillMaxHeight().pointerInput(widthPx) {
                detectHorizontalDragGestures(
                    onDragEnd = {
                        val end = dragged ?: -widthPx
                        dragged = null
                        if (end > -widthPx * 0.7f) onOpenChange(true)
                    },
                    onDragCancel = { dragged = null },
                ) { _, amount -> dragged = ((dragged ?: -widthPx) + amount).coerceIn(-widthPx, 0f) }
            })
        }
    }
}
