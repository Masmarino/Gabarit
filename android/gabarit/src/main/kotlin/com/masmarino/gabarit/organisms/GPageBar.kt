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
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

/** A page's top bar. In a sheet, or with `onClose`: the sheets' bar, its `validation`, the title large below. */
@Composable
fun GPageBar(
    title: String? = null,
    subtitle: String? = null,
    onBack: (() -> Unit)? = null,
    center: (@Composable () -> Unit)? = null,
    start: (@Composable () -> Unit)? = null,
    logo: (@Composable () -> Unit)? = null,
    floating: Boolean = false,
    modifier: Modifier = Modifier,
    onClose: (() -> Unit)? = null,
    validation: GValidation? = null,
    actions: @Composable RowScope.() -> Unit = {},
) {
    val back = if (LocalGNoBack.current) null else onBack
    val words = LocalGWords.current
    if (!floating && (LocalGInSheet.current || onClose != null) && start == null && center == null && logo == null) {
        Column(modifier.fillMaxWidth().windowInsetsPadding(WindowInsets.statusBars).padding(top = 16.dp)) {
            GSheetBar(onClose, onBack = back, validation = validation, actions = actions)
            if (title != null) GSheetLargeTitle(title, subtitle)
            Refusal(validation)
        }
        return
    }
    if (floating) {
        GTopBar(modifier = modifier, floating = true, title = if (start == null) title else null, subtitle = subtitle, back = back, backTitle = words.back,
            leading = {
                if (logo != null && back == null) { logo(); Spacer(Modifier.width(4.dp)) }
                start?.invoke()
            },
            center = center, trailing = actions)
        return
    }
    val colors = G.colors
    CompositionLocalProvider(LocalContentColor provides colors.ink) {
        Box(modifier.fillMaxWidth().windowInsetsPadding(WindowInsets.statusBars)
            .padding(start = if (back != null) 10.dp else 16.dp, end = 12.dp, top = 4.dp, bottom = 4.dp).heightIn(min = 48.dp),
            contentAlignment = Alignment.CenterStart) {
            Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                if (back != null) { GBarButton("chevron.left", words.back, onClick = back); Spacer(Modifier.width(8.dp)) }
                if (logo != null && back == null) { logo(); Spacer(Modifier.width(8.dp)) }
                start?.invoke()
                if (start == null && title != null && center == null) {
                    GBarTitle(title, subtitle, G.type.headline.copy(fontSize = 17.sp), colors.ink, colors.ink2, Modifier.weight(1f))
                } else Spacer(Modifier.weight(1f))
                Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp), content = actions)
            }
            if (center != null) Box(Modifier.align(Alignment.Center)) { center() }
        }
    }
}
