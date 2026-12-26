package com.masmarino.gabarit

import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.padding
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
import androidx.compose.ui.Modifier
import androidx.compose.ui.layout.layout
import androidx.compose.ui.unit.dp
import kotlin.math.roundToInt

// A short sheet stops at the end of its content, and floats at the bottom of the screen, as on the iPhone; one that
// scrolls takes the whole height (5.2).

/** Beyond this part of the height offered, the sheet takes it all (about 80 % of the screen, as on the iPhone). */
private const val SHORT_PART = 0.87f

/** Already short, it stays so a little further: its margins make it narrower, so taller. */
private const val KEPT_PART = 0.93f

/** The radius of the iPhone's sheets, short or fully open. */
private val RADIUS = 38.dp

/** A sheet's corners: all round when it floats, only the top ones when it touches the bottom. */
fun gSheetCorners(short: Boolean) =
    if (short) RoundedCornerShape(RADIUS) else RoundedCornerShape(topStart = RADIUS, topEnd = RADIUS)

/** The margin around a sheet that floats. */
fun Modifier.gSheetMargin(short: Boolean) = if (short) padding(PaddingValues(start = 8.dp, end = 8.dp, bottom = 8.dp)) else this

/** The height of a sheet whose page is a lazy form (`GLazyForm`), which says it once laid. */
@Stable
class GSheetHeight {
    /** The content's height, in pixels; null: not known yet, or more than the screen. */
    var content by mutableStateOf<Int?>(null)
        internal set
    /** The sheet's height as laid. */
    internal var laid = 0
    var short by mutableStateOf(false)
        private set

    fun Modifier.fitted(): Modifier = layout { measurable, c ->
        val wanted = content
        val shortHere = wanted != null && wanted < c.maxHeight * (if (short) KEPT_PART else SHORT_PART)
        val h = if (shortHere) wanted!! else c.maxHeight
        laid = h
        short = shortHere
        val p = measurable.measure(c.copy(minWidth = c.maxWidth, minHeight = h, maxHeight = h))
        layout(p.width, p.height) { p.place(0, 0) }
    }
}

/** Set by the sheet that fits its content; null in a page, or in a sheet that is always whole. */
val LocalGSheetHeight = compositionLocalOf<GSheetHeight?> { null }

/** Tells the sheet this form's height, once all its rows are laid. */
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

/**
 * A panel as tall as what it holds, or the whole height if that asks for almost as much (or holds a lazy list, whose
 * height cannot be asked beforehand). `chosen`: what was decided.
 */
internal fun Modifier.gContentHeight(already: Boolean, chosen: (short: Boolean) -> Unit): Modifier = layout { measurable, c ->
    val wanted = try { measurable.maxIntrinsicHeight(c.maxWidth) } catch (_: IllegalStateException) { c.maxHeight }
    val short = wanted < (c.maxHeight * (if (already) KEPT_PART else SHORT_PART)).roundToInt()
    val h = if (short) wanted else c.maxHeight
    chosen(short)
    val p = measurable.measure(c.copy(minWidth = c.maxWidth, minHeight = h, maxHeight = h))
    layout(p.width, p.height) { p.place(0, 0) }
}
