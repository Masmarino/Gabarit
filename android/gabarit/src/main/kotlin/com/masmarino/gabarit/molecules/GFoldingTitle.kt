package com.masmarino.gabarit

import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.input.nestedscroll.nestedScroll
import androidx.compose.ui.layout.IntrinsicMeasurable
import androidx.compose.ui.layout.IntrinsicMeasureScope
import androidx.compose.ui.layout.LayoutModifier
import androidx.compose.ui.layout.Measurable
import androidx.compose.ui.layout.MeasureResult
import androidx.compose.ui.layout.MeasureScope
import androidx.compose.ui.layout.layout
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.dp
import kotlin.math.roundToInt

/** A page whose large title goes with what scrolls, wherever the list is inside. */
@Composable
fun GTitledPage(modifier: Modifier = Modifier, content: @Composable BoxScope.() -> Unit) {
    val fold = remember { GTitleFold() }
    CompositionLocalProvider(LocalGTitleFold provides fold) { Box(modifier.nestedScroll(fold.connection), content = content) }
}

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
