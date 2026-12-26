package com.masmarino.gabarit

import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.input.nestedscroll.NestedScrollConnection
import androidx.compose.ui.input.nestedscroll.NestedScrollSource
import androidx.compose.ui.input.nestedscroll.nestedScroll
import androidx.compose.ui.layout.IntrinsicMeasurable
import androidx.compose.ui.layout.IntrinsicMeasureScope
import androidx.compose.ui.layout.LayoutModifier
import androidx.compose.ui.layout.Measurable
import androidx.compose.ui.layout.MeasureResult
import androidx.compose.ui.layout.MeasureScope
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.dp
import kotlin.math.roundToInt

// A sheet page's title, as in the iPhone's Settings (5.2): large at first, it rises with what scrolls; once under the
// bar, it comes back there small, in the middle.

/** How far a page's large title has risen, and what makes it rise. */
@Stable
class GTitleFold(private val active: () -> Boolean = { true }) {
    /** In pixels, from 0 (the whole title) to `run`. */
    var folded by mutableFloatStateOf(0f)
        internal set
    internal var title by mutableStateOf("")
    /** The height the title may lose; 0: the page has no large title. */
    internal var run = 0f
    /** From where the name no longer reads. */
    internal var threshold by mutableFloatStateOf(Float.MAX_VALUE)
    val small by derivedStateOf { folded > 0f && folded >= threshold }
    /** The page really scrolls: one shorter than the screen keeps its title. */
    private var scrolls = false

    internal fun forget() { folded = 0f; run = 0f; threshold = Float.MAX_VALUE; title = ""; scrolls = false }

    val connection = object : NestedScrollConnection {
        // Down the page: the title goes first, then the list scrolls.
        override fun onPreScroll(available: Offset, source: NestedScrollSource): Offset {
            if (available.y >= 0f || !scrolls || !active() || folded >= run) return Offset.Zero
            val before = folded
            folded = (before - available.y).coerceAtMost(run)
            return Offset(0f, before - folded)
        }

        // Up the page: the list comes back to its start, then the title comes down.
        override fun onPostScroll(consumed: Offset, available: Offset, source: NestedScrollSource): Offset {
            if (consumed.y < 0f) scrolls = true
            else if (available.y < 0f && folded == 0f) scrolls = false
            if (available.y <= 0f || folded <= 0f) return Offset.Zero
            val before = folded
            folded = (before - available.y).coerceAtLeast(0f)
            return Offset(0f, before - folded)
        }
    }
}

/** The page one is on, if its title can fold. */
val LocalGTitleFold = compositionLocalOf<GTitleFold?> { null }

/** A page whose large title goes with what scrolls, wherever the list is inside. */
@Composable
fun GTitledPage(modifier: Modifier = Modifier, content: @Composable BoxScope.() -> Unit) {
    val fold = remember { GTitleFold() }
    CompositionLocalProvider(LocalGTitleFold provides fold) { Box(modifier.nestedScroll(fold.connection), content = content) }
}

/** What stays under the bar once the title is gone: the list does not touch the buttons. */
private val REST = 8.dp

/** The large title: `content`, which folds under the bar. `title`: what the bar shows then. */
@Composable
fun GFoldingTitle(title: String, content: @Composable () -> Unit) {
    val fold = LocalGTitleFold.current
    if (fold == null) { content(); return }
    SideEffect { fold.title = title }
    DisposableEffect(fold) { onDispose { fold.forget() } }
    val density = LocalDensity.current
    val (rest, threshold) = with(density) { REST.toPx() to 48.dp.toPx() }
    val line = G.colors.hairline
    val strength by animateFloatAsState(if (fold.small) 1f else 0f, label = "line")
    Box(Modifier.drawWithContent {
        drawContent()
        // The fine line under the bar, once the title is gone.
        if (strength > 0f) drawLine(line, Offset(0f, size.height), Offset(size.width, size.height), 1.dp.toPx(), alpha = strength)
    }.clipToBounds().then(remember(fold, rest, threshold) { Folding(fold, rest, threshold) })) { content() }
}

private class Folding(val fold: GTitleFold, val rest: Float, val threshold: Float) : LayoutModifier {
    override fun MeasureScope.measure(measurable: Measurable, constraints: Constraints): MeasureResult {
        val p = measurable.measure(constraints)
        fold.run = (p.height - rest).coerceAtLeast(0f)
        fold.threshold = threshold.coerceAtMost(fold.run)
        val h = (p.height - fold.folded.coerceAtMost(fold.run)).roundToInt()
        return layout(p.width, h) { p.place(0, h - p.height) }
    }

    // A sheet's height is decided on the whole title.
    override fun IntrinsicMeasureScope.minIntrinsicHeight(measurable: IntrinsicMeasurable, width: Int) = measurable.minIntrinsicHeight(width)
    override fun IntrinsicMeasureScope.maxIntrinsicHeight(measurable: IntrinsicMeasurable, width: Int) = measurable.maxIntrinsicHeight(width)
}
