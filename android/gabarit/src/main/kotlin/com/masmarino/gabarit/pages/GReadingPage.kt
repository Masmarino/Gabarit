package com.masmarino.gabarit

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/** A page one reads from top to bottom: its bar, then its cards, 16 from the edges and `gap` apart, which scroll. */
@Composable
fun GReadingPage(
    title: String?,
    onBack: () -> Unit,
    subtitle: String? = null,
    gap: Dp = 12.dp,
    actions: @Composable RowScope.() -> Unit = {},
    ground: @Composable () -> Unit = {},
    content: LazyListScope.() -> Unit,
) {
    Box(Modifier.fillMaxSize()) {
        ground()
        Column(Modifier.fillMaxSize()) {
            GPageBar(title = title, subtitle = subtitle, onBack = onBack, actions = actions)
            LazyColumn(contentPadding = PaddingValues(16.dp), verticalArrangement = Arrangement.spacedBy(gap), content = content)
        }
    }
}
