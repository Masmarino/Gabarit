package com.masmarino.gabarit

import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/** A grid of choices that fills the width and does not scroll by itself: as many columns as `minWidth` allows. */
@Composable
fun <T> GTileGrid(items: List<T>, minWidth: Dp, modifier: Modifier = Modifier, content: @Composable (T) -> Unit) {
    BoxWithConstraints(modifier.fillMaxWidth()) {
        val columns = ((maxWidth + 12.dp) / (minWidth + 12.dp)).toInt().coerceAtLeast(1)
        Column(verticalArrangement = Arrangement.spacedBy(14.dp)) { GGridRows(items, columns, 12.dp, content) }
    }
}

/** A grid of cards, `columns` in a row; the last row is filled with nothing. */
@Composable
fun <T> GCardGrid(items: List<T>, columns: Int, modifier: Modifier = Modifier, card: @Composable (T) -> Unit) {
    Column(modifier.fillMaxWidth().padding(10.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) { GGridRows(items, columns, 10.dp, card) }
}

@Composable
private fun <T> GGridRows(items: List<T>, columns: Int, gap: Dp, content: @Composable (T) -> Unit) {
    items.chunked(columns).forEach { line ->
        Row(horizontalArrangement = Arrangement.spacedBy(gap)) {
            line.forEach { Box(Modifier.weight(1f)) { content(it) } }
            repeat(columns - line.size) { Spacer(Modifier.weight(1f)) }
        }
    }
}

/** A small card of a grid (an emoji, a sound), on glass; a long press opens its `menu` (a tap too, without `onClick`). */
@OptIn(ExperimentalFoundationApi::class)
@Composable
fun GMenuCard(menuTitle: String, modifier: Modifier = Modifier, onClick: (() -> Unit)? = null, menu: @Composable (close: () -> Unit) -> Unit,
              content: @Composable ColumnScope.() -> Unit) {
    var open by remember { mutableStateOf(false) }
    Box(modifier) {
        Column(Modifier.fillMaxWidth().gGlassCard(RoundedCornerShape(GRadius.lg))
            .combinedClickable(onClick = { onClick?.invoke() ?: run { open = true } }, onLongClick = { open = true }, onLongClickLabel = menuTitle)
            .padding(vertical = 12.dp, horizontal = 8.dp),
            horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(6.dp), content = content)
        GDropdownMenu(open, { open = false }) { menu { open = false } }
    }
}
