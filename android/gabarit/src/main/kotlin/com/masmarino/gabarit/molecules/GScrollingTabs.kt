package com.masmarino.gabarit

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.animateScrollBy
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.wrapContentHeight
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp

/** Underlined tabs that scroll sideways. `icon`: before a tab's name. */
@Composable
fun GScrollingTabs(tabs: List<String>, selected: String, onSelect: (String) -> Unit, modifier: Modifier = Modifier, icon: (String) -> String? = { null }) {
    val colors = G.colors
    val list = rememberLazyListState()
    LaunchedEffect(selected) {
        val index = tabs.indexOf(selected)
        val info = list.layoutInfo
        val visible = info.visibleItemsInfo.firstOrNull { it.index == index }
        if (visible == null) list.animateScrollToItem(index)
        else list.animateScrollBy((visible.offset + visible.size / 2 - (info.viewportStartOffset + info.viewportEndOffset) / 2).toFloat())
    }
    Box(modifier.fillMaxWidth()) {
        GDivider(Modifier.align(Alignment.BottomStart))
        LazyRow(state = list, horizontalArrangement = Arrangement.spacedBy(20.dp), contentPadding = PaddingValues(horizontal = 16.dp)) {
            items(tabs, key = { it }) { tab ->
                val active = tab == selected
                Box(Modifier.height(GControlMetrics.touchTarget).semantics { this.selected = active }.clickable(role = Role.Tab) { onSelect(tab) }, contentAlignment = Alignment.Center) {
                    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                        icon(tab)?.let { GIcon(it, null, tint = colors.textDiscret, modifier = Modifier.size(11.dp)) }
                        Text(tab, style = if (active) G.type.callout.copy(fontWeight = FontWeight.SemiBold) else G.type.callout,
                            color = if (active) colors.textPrimary else colors.textSecondary)
                    }
                    if (active) Box(Modifier.matchParentSize().wrapContentHeight(Alignment.Bottom).height(2.5.dp).background(colors.accent))
                }
            }
        }
    }
}

/** A few headings to go between, a short line of the accent under the current one. */
@Composable
fun GUnderlineTabs(tabs: List<String>, selected: Int, modifier: Modifier = Modifier, onSelect: (Int) -> Unit) {
    val colors = G.colors
    Row(modifier, horizontalArrangement = Arrangement.spacedBy(20.dp)) {
        tabs.forEachIndexed { i, title ->
            Column(Modifier.selectable(i == selected, role = Role.Tab) { onSelect(i) }, horizontalAlignment = Alignment.CenterHorizontally) {
                Text(title, style = G.type.headline, color = if (i == selected) colors.textPrimary else colors.textDiscret, modifier = Modifier.padding(vertical = 6.dp))
                Box(Modifier.width(28.dp).height(3.dp).background(if (i == selected) colors.accent else Color.Transparent, RoundedCornerShape(2.dp)))
            }
        }
    }
}
