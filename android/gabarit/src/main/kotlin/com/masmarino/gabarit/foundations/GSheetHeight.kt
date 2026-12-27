package com.masmarino.gabarit

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.layout.layout
import androidx.compose.ui.unit.dp
import kotlin.math.roundToInt

/** Beyond this part of the height offered, the sheet takes it all. */
private const val SHORT_PART = 0.87f

/** Already short, it stays so a little further: its margins make it narrower, so taller. */
private const val KEPT_PART = 0.93f

private val RADIUS = 38.dp

internal fun gSheetCorners(short: Boolean) =
    if (short) RoundedCornerShape(RADIUS) else RoundedCornerShape(topStart = RADIUS, topEnd = RADIUS)

internal fun Modifier.gSheetMargin(short: Boolean) = if (short) padding(PaddingValues(start = 8.dp, end = 8.dp, bottom = 8.dp)) else this

@Stable
internal class GSheetHeight {
    /** The content's height, in pixels; null: not known yet, or more than the screen. */
    var content by mutableStateOf<Int?>(null)
        internal set
    internal var laid = 0
    var short by mutableStateOf(false)
        private set

    fun Modifier.fitted(): Modifier = layout { measurable, c ->
        val wanted = content
        val shortHere = wanted != null && wanted < c.maxHeight * (if (short) KEPT_PART else SHORT_PART)
        val h = if (shortHere) wanted else c.maxHeight
        laid = h
        short = shortHere
        val p = measurable.measure(c.copy(minWidth = c.maxWidth, minHeight = h, maxHeight = h))
        layout(p.width, p.height) { p.place(0, 0) }
    }
}

internal val LocalGSheetHeight = compositionLocalOf<GSheetHeight?> { null }

@Composable
internal fun GTellSheetHeight(list: LazyListState) {
    val sheet = LocalGSheetHeight.current ?: return
    val fold = LocalGTitleFold.current
    LaunchedEffect(list, sheet, fold) {
        snapshotFlow {
            val i = list.layoutInfo
            val last = i.visibleItemsInfo.lastOrNull()
            if (last == null || i.visibleItemsInfo.size < i.totalItemsCount) null
            else {
                val first = i.visibleItemsInfo.first()
                val content = last.offset + last.size - first.offset + i.beforeContentPadding + i.afterContentPadding
                // The folded title left its room to the list: the sheet still counts it.
                content - i.viewportSize.height + (fold?.folded?.roundToInt() ?: 0)
            }
        }.collect { missing -> sheet.content = missing?.let { sheet.laid + it } }
    }
}

/** The height of a lazy list cannot be asked beforehand: a panel that holds one takes the whole height. */
internal fun Modifier.gContentHeight(already: Boolean, chosen: (short: Boolean) -> Unit): Modifier = layout { measurable, c ->
    val wanted = try { measurable.maxIntrinsicHeight(c.maxWidth) } catch (_: IllegalStateException) { c.maxHeight }
    val short = wanted < (c.maxHeight * (if (already) KEPT_PART else SHORT_PART)).roundToInt()
    val h = if (short) wanted else c.maxHeight
    chosen(short)
    val p = measurable.measure(c.copy(minWidth = c.maxWidth, minHeight = h, maxHeight = h))
    layout(p.width, p.height) { p.place(0, 0) }
}

@Composable
internal fun BoxScope.GSheetHandle() {
    Box(Modifier.align(Alignment.TopCenter).padding(top = 6.dp).size(width = 36.dp, height = 5.dp)
        .clip(RoundedCornerShape(3.dp)).background(G.colors.border))
}
