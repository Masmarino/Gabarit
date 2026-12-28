package com.masmarino.gabarit

import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp

/** The pictures of a set, small, under the one shown large. The current one stays in the middle. `title`: read aloud, for the rank given (from 1). */
@Composable
fun GThumbnailStrip(count: Int, current: Int, title: (Int) -> String, onChoose: (Int) -> Unit, modifier: Modifier = Modifier, itemKey: ((Int) -> Any)? = null,
                    picture: @Composable BoxScope.(Int) -> Unit) {
    val side = 48.dp
    val shape = RoundedCornerShape(10.dp)
    val row = rememberLazyListState(current.coerceIn(0, maxOf(count - 1, 0)))
    BoxWithConstraints(modifier.fillMaxWidth(), contentAlignment = Alignment.Center) {
        val toMiddle = with(LocalDensity.current) { ((maxWidth - side) / 2 - 16.dp).roundToPx() }
        LaunchedEffect(current, toMiddle) { if (current in 0 until count) row.animateScrollToItem(current, -toMiddle) }
        LazyRow(state = row, contentPadding = PaddingValues(horizontal = 16.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            items(count, key = itemKey) { index ->
                val chosen = index == current
                val strength by animateFloatAsState(if (chosen) 1f else 0.5f, label = "thumbnail")
                Box(Modifier.size(side).alpha(strength).clip(shape).background(Color.White.copy(alpha = 0.12f))
                    .selectable(chosen, role = Role.Tab) { onChoose(index) }
                    .semantics { contentDescription = title(index + 1) }) {
                    picture(index)
                    if (chosen) Box(Modifier.matchParentSize().border(2.dp, Color.White.copy(alpha = 0.95f), shape))
                }
            }
        }
    }
}
