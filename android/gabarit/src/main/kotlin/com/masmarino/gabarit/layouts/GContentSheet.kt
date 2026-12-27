package com.masmarino.gabarit

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.statusBars
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.windowInsetsTopHeight
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.nestedscroll.nestedScroll
import androidx.compose.ui.unit.dp

/** A panel that rises from the bottom. `full`: for a content that scrolls without saying its height; `fixed`: only its buttons close it. */
@Composable
fun GContentSheet(onClose: () -> Unit, underBar: Boolean = false, fixed: Boolean = false, full: Boolean = false, edgeToEdge: Boolean = false,
                  content: @Composable ColumnScope.() -> Unit) {
    GBottomSheet(onDismiss = onClose, modifier = Modifier.statusBarsPadding().padding(top = 18.dp), handle = false,
        ground = Color.Transparent, dismissible = !fixed, contentWindowInsets = { WindowInsets(0) }) {
        var short by remember { mutableStateOf(false) }
        Box(Modifier.gSheetMargin(short).then(if (full) Modifier.fillMaxSize() else Modifier.gContentHeight(short) { short = it })
            .clip(gSheetCorners(short)).gPageGround()) {
            val fold = remember { GTitleFold { !short } }
            CompositionLocalProvider(LocalGSheetShape provides gSheetCorners(short), LocalGTitleFold provides fold) {
                Column(Modifier.fillMaxSize().nestedScroll(fold.connection).padding(top = if (edgeToEdge) 0.dp else 16.dp)
                    .then(if (underBar) Modifier else Modifier.navigationBarsPadding()), content = content)
            }
            GSheetHandle()
        }
    }
}

/** The header of a `GContentSheet`: the same bar and the same title as a sheet's page. */
@Composable
fun GSheetHeader(title: String, summary: String? = null, onClose: () -> Unit, validation: GValidation? = null,
                 actions: @Composable RowScope.() -> Unit = {}) {
    GSheetBar(onClose, validation = validation, actions = actions)
    GSheetLargeTitle(title, summary)
    Refusal(validation)
}

/** A page's header: its bar, then the title large, its sentence, and the validation's refusal if any. */
@Composable
fun GPageHeader(
    title: String,
    summary: String? = null,
    onBack: (() -> Unit)? = null,
    onClose: (() -> Unit)? = null,
    closeTitle: String = LocalGWords.current.close,
    validation: GValidation? = null,
    actions: @Composable RowScope.() -> Unit = {},
) {
    val sheet = LocalGSheetClose.current
    val back = if (LocalGSheetRoot.current) null else onBack
    val close = onClose ?: if (back != null) null else sheet ?: onBack
    Column(Modifier.fillMaxWidth()) {
        Spacer(Modifier.fillMaxWidth().windowInsetsTopHeight(WindowInsets.statusBars))
        Column(Modifier.padding(top = if (sheet != null) 16.dp else 6.dp)) {
            GSheetBar(close, closeTitle, back, validation, actions)
            GSheetLargeTitle(title, summary)
            Refusal(validation)
        }
    }
}
