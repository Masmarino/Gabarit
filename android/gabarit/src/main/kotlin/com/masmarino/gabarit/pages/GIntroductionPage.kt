package com.masmarino.gabarit

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.pager.HorizontalPager
import androidx.compose.foundation.pager.PagerState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp

/** The first launch, page after page: the brand and the way to skip above, the pages, then the dashes and the buttons. */
@Composable
fun ColumnScope.GIntroduction(
    state: PagerState,
    description: String,
    brand: @Composable () -> Unit,
    skip: @Composable () -> Unit,
    buttons: @Composable () -> Unit,
    page: @Composable (Int) -> Unit,
) {
    Row(Modifier.fillMaxWidth().height(52.dp).padding(horizontal = 20.dp), verticalAlignment = Alignment.CenterVertically) {
        brand()
        Spacer(Modifier.weight(1f))
        skip()
    }
    HorizontalPager(state, Modifier.weight(1f).fillMaxWidth()) { page(it) }
    Column(Modifier.fillMaxWidth().widthIn(max = 520.dp).padding(start = 20.dp, end = 20.dp, bottom = 12.dp).align(Alignment.CenterHorizontally),
        horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(16.dp)) {
        GPageDashes(state.pageCount, state.currentPage, description)
        buttons()
    }
}

/** A page of a `GIntroduction`. `centered`: in the middle of a large screen. */
@Composable
fun GIntroductionPage(
    title: String,
    text: String,
    points: List<Pair<String, String>>,
    centered: Boolean = false,
    picture: @Composable BoxScope.() -> Unit,
) {
    val colors = G.colors
    Box(Modifier.fillMaxSize(), contentAlignment = if (centered) Alignment.Center else Alignment.TopCenter) {
        Column(Modifier.widthIn(max = 520.dp).fillMaxWidth().verticalScroll(rememberScrollState())
            .padding(start = 20.dp, end = 20.dp, top = 8.dp, bottom = 16.dp)) {
            Box(Modifier.fillMaxWidth().height(180.dp).padding(bottom = 20.dp), contentAlignment = Alignment.Center, content = picture)
            Text(title, style = G.type.title, color = colors.textPrimary, modifier = Modifier.padding(bottom = 10.dp))
            Text(text, style = G.type.body, color = colors.textSecondary, modifier = Modifier.padding(bottom = 24.dp))
            Column(Modifier.fillMaxWidth().gGlassCard(RoundedCornerShape(GRadius.md))) {
                points.forEachIndexed { index, (symbol, line) ->
                    if (index > 0) GDivider()
                    Row(Modifier.fillMaxWidth().padding(horizontal = 14.dp, vertical = 11.dp), verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                        GIcon(symbol, null, tint = colors.accent, modifier = Modifier.size(20.dp))
                        Text(line, style = G.type.callout, color = colors.textPrimary, modifier = Modifier.weight(1f))
                    }
                }
            }
        }
    }
}
