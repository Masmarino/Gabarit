package com.masmarino.gabarit

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.windowInsetsBottomHeight
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp

/** A form that scrolls under the navigation bar. `sectionGaps`: false with `gFormSectionRows`, which brings its own. */
@Composable
fun GLazyForm(modifier: Modifier = Modifier, sectionGaps: Boolean = true, content: LazyListScope.() -> Unit) {
    val list = rememberLazyListState()
    GTellSheetHeight(list)
    LazyColumn(
        modifier.fillMaxSize(), state = list,
        contentPadding = PaddingValues(start = GFormMetrics.pageMargin, end = GFormMetrics.pageMargin, top = 16.dp, bottom = 12.dp),
        verticalArrangement = Arrangement.spacedBy(if (sectionGaps) GFormMetrics.sectionSpacing else 0.dp),
    ) {
        content()
        gNavigationBarSpace()
    }
}

/** The room of Android's navigation bar, at the end of a page that scrolls under it. */
@Composable
fun GNavigationBarSpacer(modifier: Modifier = Modifier) {
    Spacer(modifier.windowInsetsBottomHeight(WindowInsets.navigationBars))
}

/** The room of Android's navigation bar, as a lazy list's last item. */
fun LazyListScope.gNavigationBarSpace() {
    item(key = "gabarit.navigationBar", contentType = "gabarit.navigationBar") { GNavigationBarSpacer() }
}
