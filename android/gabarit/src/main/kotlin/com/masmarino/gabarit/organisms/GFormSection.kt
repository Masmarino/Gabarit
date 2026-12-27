package com.masmarino.gabarit

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/** A form's section: its title, its rows in a card, a quiet sentence below. `separated`: its rows draw their line (`divider`). */
@Composable
fun GFormSection(title: String? = null, footer: String? = null, modifier: Modifier = Modifier, separated: Boolean = false,
                 content: @Composable ColumnScope.() -> Unit) {
    Column(modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        if (title != null) GFormSectionTitle(title)
        Column(Modifier.fillMaxWidth().gCard().padding(vertical = if (separated) 0.dp else CARD_EDGE)) {
            CompositionLocalProvider(LocalGFormCard provides true, LocalGRowDividers provides separated) { content() }
        }
        if (footer != null) Text(footer, style = G.type.footnote, color = G.colors.textDiscret, modifier = Modifier.padding(horizontal = 4.dp))
    }
}

private val CARD_EDGE = 4.dp

/** A section's title, above its card (a heading for screen readers). */
@Composable
fun GFormSectionTitle(title: String, modifier: Modifier = Modifier) {
    Text(title, style = G.type.headline, color = G.colors.textPrimary, modifier = modifier.padding(horizontal = 4.dp).semantics { heading() })
}

/** A form's section as one item of a lazy list. */
fun LazyListScope.gFormSection(title: String? = null, footer: String? = null, key: Any? = title, separated: Boolean = false,
                               content: @Composable ColumnScope.() -> Unit) {
    item(key = key) { GFormSection(title, footer, separated = separated, content = content) }
}

/** A section whose rows are each an item of the lazy list, for a list that puts no space between its items. */
fun LazyListScope.gFormSectionRows(
    title: String?,
    key: Any,
    count: Int,
    rowKey: (Int) -> Any,
    gap: Dp = GFormMetrics.sectionSpacing,
    row: @Composable ColumnScope.(Int) -> Unit,
) {
    item(key = key) {
        Column(Modifier.fillMaxWidth().padding(top = gap, bottom = 8.dp)) { if (title != null) GFormSectionTitle(title) }
    }
    items(count, key = rowKey) { index -> GFormCardSlice(first = index == 0, last = index == count - 1) { row(index) } }
}

@Composable
private fun GFormCardSlice(first: Boolean, last: Boolean, content: @Composable ColumnScope.() -> Unit) {
    Column(Modifier.fillMaxWidth().gGlassSlice(first, last).clip(gSliceShape(first, last))
        .padding(top = if (first) CARD_EDGE else 0.dp, bottom = if (last) CARD_EDGE else 0.dp)) {
        CompositionLocalProvider(LocalGFormCard provides true) { content() }
    }
}

/** A form's buttons, side by side on the right (`leading`: on the left). */
@Composable
fun GFormButtons(leading: Boolean = false, content: @Composable () -> Unit) {
    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp, if (leading) Alignment.Start else Alignment.End)) { content() }
}
