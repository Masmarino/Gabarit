package com.masmarino.gabarit

import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.layout.layout
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

/** A sheet's bar: the cross or the way back on the left, the validation on the right. */
@Composable
fun GSheetBar(onClose: (() -> Unit)?, closeTitle: String = LocalGWords.current.close, onBack: (() -> Unit)? = null,
              validation: GValidation? = null, actions: @Composable RowScope.() -> Unit = {}) {
    var left by remember { mutableIntStateOf(0) }
    var right by remember { mutableIntStateOf(0) }
    val words = LocalGWords.current
    Box(Modifier.fillMaxWidth().padding(horizontal = 16.dp).heightIn(min = GControlMetrics.touchTarget), contentAlignment = Alignment.CenterStart) {
        LocalGTitleFold.current?.let { SmallTitle(it, { left }, { right }) }
        Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
            Box(Modifier.onSizeChanged { left = it.width }) {
                if (onBack != null) GSheetBarButton("chevron.left", words.back, onBack)
                else if (onClose != null) GSheetBarButton("xmark", closeTitle, onClose)
            }
            Spacer(Modifier.weight(1f))
            Row(Modifier.onSizeChanged { right = it.width }, verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                actions()
                if (validation != null) GButton(validation.title ?: words.save, validation.action, variant = GButtonVariant.Primary, compact = false,
                    enabled = validation.enabled)
            }
        }
    }
}

@Composable
private fun SmallTitle(fold: GTitleFold, left: () -> Int, right: () -> Int) {
    val strength by animateFloatAsState(if (fold.small) 1f else 0f, tween(180), label = "small title")
    if (strength == 0f) return
    Text(fold.title, style = G.type.headline.copy(fontSize = 17.sp), color = G.colors.ink, maxLines = 1, overflow = TextOverflow.Ellipsis,
        modifier = Modifier.semantics { heading() }.graphicsLayer { alpha = strength }.layout { measurable, c ->
            val margin = 10.dp.roundToPx()
            val start = left() + margin
            val end = (c.maxWidth - right() - margin).coerceAtLeast(start)
            val p = measurable.measure(c.copy(minWidth = 0, maxWidth = end - start))
            layout(c.maxWidth, p.height) { p.place(((c.maxWidth - p.width) / 2).coerceIn(start, end - p.width), 0) }
        })
}

/** A sheet page's title and its sentence; it folds as the page scrolls. */
@Composable
fun GSheetLargeTitle(title: String, summary: String? = null) = GFoldingTitle(title) {
    Column(Modifier.fillMaxWidth().padding(start = 20.dp, end = 20.dp, top = 24.dp, bottom = 12.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
        Text(title, style = G.type.title, color = G.colors.ink, modifier = Modifier.semantics { heading() })
        if (!summary.isNullOrEmpty()) Text(summary, style = G.type.body, color = G.colors.ink2)
    }
}

@Composable
internal fun Refusal(validation: GValidation?) {
    validation?.refusal?.let {
        Text(it, style = G.type.callout, color = GTone.Error.base, modifier = Modifier.padding(horizontal = 20.dp, vertical = 4.dp))
    }
}
