package com.masmarino.gabarit

import androidx.annotation.DrawableRes
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ColorFilter
import androidx.compose.ui.input.key.type
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.zIndex

/** A tab of the bottom bar: an icon by its name, or the app's own `image` drawn in the tab's colour, and a count. */
data class GTab(val id: String, val title: String, val icon: String = "", val badge: Int = 0, @param:DrawableRes val image: Int? = null)

/** The bottom bar: a pill of liquid glass over the page. `backdrop`: what scrolls under it. */
@Composable
fun GTabBar(tabs: List<GTab>, selection: String, onSelect: (String) -> Unit, modifier: Modifier = Modifier,
            backdrop: GBackdrop? = null) {
    Box(modifier.fillMaxWidth().zIndex(1f).windowInsetsPadding(WindowInsets.navigationBars)
        .padding(horizontal = GSpacing.page, vertical = 8.dp)) {
        GLiquidGlass(Modifier.fillMaxWidth(), shape = RoundedCornerShape(GRadius.full), backdrop = backdrop, keepGlass = true) {
            Row(Modifier.fillMaxWidth().padding(5.dp), horizontalArrangement = Arrangement.spacedBy(2.dp)) {
                tabs.forEach { tab -> TabItem(tab, tab.id == selection, Modifier.weight(1f)) { onSelect(tab.id) } }
            }
        }
    }
}

@Composable
private fun TabItem(tab: GTab, current: Boolean, modifier: Modifier, onClick: () -> Unit) {
    val colors = G.colors
    val tint = if (current) colors.accentText else colors.ink2
    Column(
        modifier.heightIn(min = 52.dp).clip(RoundedCornerShape(GRadius.full))
            .background(if (current) gCurrentTabGround() else Color.Transparent)
            .clickable(role = Role.Tab, onClick = onClick)
            .clearAndSetSemantics {
                contentDescription = tab.title
                selected = current
                if (tab.badge > 0) stateDescription = gBadgeText(tab.badge)
            },
        horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(2.dp, Alignment.CenterVertically),
    ) {
        Box {
            if (tab.image != null) Image(painterResource(tab.image), null, Modifier.size(22.dp), colorFilter = ColorFilter.tint(tint))
            else GIcon(tab.icon, size = 19f, weight = if (current) FontWeight.SemiBold else FontWeight.Normal, color = tint)
            if (tab.badge > 0) TabBadge(tab.badge, Modifier.align(Alignment.TopEnd).offset(14.dp, (-5).dp))
        }
        Text(tab.title, style = G.type.caption2.copy(fontWeight = if (current) FontWeight.SemiBold else FontWeight.Medium),
            color = if (current) colors.ink else colors.ink2, maxLines = 1)
    }
}

@Composable
private fun gCurrentTabGround(): Color = if (G.ground.mode == GGroundMode.LIGHT) G.colors.hover else Color.White.copy(alpha = 0.14f)

@Composable
private fun TabBadge(count: Int, modifier: Modifier) {
    Text(gBadgeText(count), style = G.type.caption2.copy(fontWeight = FontWeight.SemiBold, fontFeatureSettings = "tnum"),
        color = G.onAccent, modifier = modifier.background(G.colors.accent, RoundedCornerShape(GRadius.pill)).padding(horizontal = 5.dp, vertical = 1.dp))
}
