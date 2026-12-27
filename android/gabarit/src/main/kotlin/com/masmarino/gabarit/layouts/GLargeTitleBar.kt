package com.masmarino.gabarit

import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.statusBars
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.nestedscroll.NestedScrollConnection
import androidx.compose.ui.input.nestedscroll.NestedScrollSource
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

/** How far a page has scrolled under its `GLargeTitleBar`, in pixels. */
@Stable
class GTitleScroll {
    var value by mutableFloatStateOf(0f)

    /** Put on the page (`nestedScroll`): follows what scrolls in it, takes nothing from the gesture. */
    val connection = object : NestedScrollConnection {
        override fun onPostScroll(consumed: Offset, available: Offset, source: NestedScrollSource): Offset {
            value = (value - consumed.y).coerceAtLeast(0f)
            if (available.y > 0f) value = 0f
            return Offset.Zero
        }
    }
}

val GLargeTitleHeight = 56.dp
private val CompactTitleHeight = 48.dp

@Composable
fun gLargeTitleStyle(): TextStyle = G.type.display.copy(fontSize = 32.sp, lineHeight = 38.sp, fontWeight = FontWeight.Bold)

/** A large title that folds into a glass capsule once the page scrolls (`scroll`). `leading`: a photo before it. */
@Composable
fun GLargeTitleBar(title: String, subtitle: String? = null, modifier: Modifier = Modifier, onBack: (() -> Unit)? = null, scroll: GTitleScroll? = null,
                   leading: (@Composable () -> Unit)? = null, titleStyle: TextStyle? = null, onTitleClick: (() -> Unit)? = null, titleClickLabel: String? = null,
                   backdrop: GBackdrop? = null, actions: @Composable RowScope.() -> Unit = {}) {
    val colors = G.colors
    val density = LocalDensity.current
    val threshold = with(density) { (GLargeTitleHeight - 8.dp).toPx() }
    val folded by animateFloatAsState(if ((scroll?.value ?: 0f) > threshold) 1f else 0f, GMotion.smooth(), label = "title")
    var actionsWidth by remember { mutableStateOf(0) }
    Box(modifier.fillMaxWidth().windowInsetsPadding(WindowInsets.statusBars).padding(top = 4.dp).height(GLargeTitleHeight + (CompactTitleHeight - GLargeTitleHeight) * folded)) {
        if (folded > 0f) Box(Modifier.matchParentSize().padding(horizontal = 8.dp, vertical = 2.dp).graphicsLayer { alpha = folded }
            .gLiquidGlass(RoundedCornerShape(GRadius.full), backdrop, keepGlass = true)) {
            val edge = maxOf(with(density) { actionsWidth.toDp() }, if (onBack != null || leading != null) 48.dp else 0.dp) + 12.dp
            Text(title, style = G.type.headline.copy(fontSize = 17.sp), color = colors.ink, maxLines = 1, overflow = TextOverflow.Ellipsis,
                textAlign = TextAlign.Center, modifier = Modifier.align(Alignment.Center).fillMaxWidth().padding(horizontal = edge))
        }
        Row(Modifier.fillMaxSize().padding(start = if (onBack != null) 10.dp else 16.dp, end = 16.dp), verticalAlignment = Alignment.CenterVertically) {
            if (onBack != null) {
                GBarButton("chevron.left", LocalGWords.current.back, backdrop = backdrop, onClick = onBack)
                Spacer(Modifier.width(10.dp))
            }
            Row(Modifier.weight(1f), verticalAlignment = Alignment.CenterVertically) {
                Row(
                    (if (onTitleClick != null) Modifier.clip(RoundedCornerShape(GRadius.lg))
                        .clickable(role = Role.Button, onClickLabel = titleClickLabel, onClick = onTitleClick)
                        .semantics(mergeDescendants = true) { heading() } else Modifier).padding(end = if (onTitleClick != null) 6.dp else 0.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    if (leading != null) { leading(); Spacer(Modifier.width(10.dp)) }
                    Column(Modifier.weight(1f, fill = false).graphicsLayer { alpha = 1f - folded }
                        .then(if (onTitleClick == null) Modifier.semantics(mergeDescendants = true) { heading() } else Modifier)) {
                        Text(title, style = titleStyle ?: gLargeTitleStyle(), color = colors.ink, maxLines = 1, overflow = TextOverflow.Ellipsis)
                        if (!subtitle.isNullOrEmpty()) Text(subtitle, style = G.type.caption, color = colors.ink2, maxLines = 1, overflow = TextOverflow.Ellipsis)
                    }
                    if (onTitleClick != null) {
                        Spacer(Modifier.width(6.dp))
                        Box(Modifier.graphicsLayer { alpha = 1f - folded }) { GIcon("chevron.down", size = 12f, color = colors.ink2) }
                    }
                }
            }
            Row(Modifier.onSizeChanged { actionsWidth = it.width }, verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(10.dp), content = actions)
        }
    }
}

/** A conversation's head: the way back, who it is with (`leading`), its buttons. */
@Composable
fun GFloatingHeader(onBack: () -> Unit, modifier: Modifier = Modifier, backdrop: GBackdrop? = null, leading: @Composable RowScope.() -> Unit,
                    actions: @Composable RowScope.() -> Unit = {}) {
    Box(modifier.fillMaxWidth()
        .gGroundFade()
        .windowInsetsPadding(WindowInsets.statusBars).padding(start = 10.dp, end = 12.dp, top = 4.dp, bottom = 22.dp)) {
        Row(Modifier.fillMaxWidth().heightIn(min = 48.dp), verticalAlignment = Alignment.CenterVertically) {
            if (!LocalGNoBack.current) {
                GBarButton("chevron.left", LocalGWords.current.back, backdrop = backdrop, onClick = onBack)
                Spacer(Modifier.width(8.dp))
            }
            Row(Modifier.weight(1f), verticalAlignment = Alignment.CenterVertically, content = leading)
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp), content = actions)
        }
    }
}
