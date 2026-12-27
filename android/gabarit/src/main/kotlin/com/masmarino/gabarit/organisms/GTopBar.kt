package com.masmarino.gabarit

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.statusBars
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.key.type
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.zIndex

/** The band on top of a screen. `statusBar` false: its room is someone else's; `floating`: a pill of liquid glass. */
@Composable
fun GTopBar(
    title: String? = null,
    modifier: Modifier = Modifier,
    subtitle: String? = null,
    back: (() -> Unit)? = null,
    backTitle: String = LocalGWords.current.back,
    statusBar: Boolean = true,
    leading: @Composable RowScope.() -> Unit = {},
    center: (@Composable () -> Unit)? = null,
    trailing: @Composable RowScope.() -> Unit = {},
    floating: Boolean = false,
) {
    val inSheet = LocalGInSheet.current
    val floats = floating && !inSheet
    val ink = if (inSheet) G.colors.textPrimary else G.colors.ink
    val quiet = if (inSheet) G.colors.textDiscret else G.colors.ink2
    val row = @Composable {
        Box(Modifier.fillMaxWidth().heightIn(min = if (floats) 52.dp else 56.dp).padding(horizontal = 4.dp), contentAlignment = Alignment.CenterStart) {
            Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                if (back != null) GFrameButton("chevron.left", backTitle, onClick = back) else Spacer(Modifier.width(8.dp))
                leading()
                if (title != null && center == null) GBarTitle(title, subtitle, G.type.headline, ink, quiet, Modifier.weight(1f).padding(horizontal = 8.dp))
                else Spacer(Modifier.weight(1f))
                Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(if (inSheet || floats) 0.dp else 6.dp)) { trailing() }
            }
            if (center != null) Box(Modifier.align(Alignment.Center)) { center() }
        }
    }
    val margins = when {
        inSheet -> Modifier
        floats -> Modifier.padding(horizontal = GSpacing.page, vertical = 6.dp)
        else -> Modifier.padding(end = 8.dp)
    }
    CompositionLocalProvider(LocalContentColor provides ink) {
        Box(modifier.fillMaxWidth().zIndex(if (inSheet) 0f else 1f)
            .then(if (statusBar) Modifier.windowInsetsPadding(WindowInsets.statusBars) else Modifier).then(margins)) {
            if (floats) GLiquidGlass(Modifier.fillMaxWidth()) { row() } else row()
        }
    }
}

@Composable
internal fun GBarTitle(title: String, subtitle: String?, style: TextStyle, ink: Color, quiet: Color, modifier: Modifier) {
    Column(modifier.semantics(mergeDescendants = true) { heading() }) {
        Text(title, style = style, color = ink, maxLines = 1, overflow = TextOverflow.Ellipsis)
        if (!subtitle.isNullOrEmpty()) Text(subtitle, style = G.type.caption, color = quiet, maxLines = 1)
    }
}
