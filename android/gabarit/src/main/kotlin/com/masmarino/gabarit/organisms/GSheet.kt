package com.masmarino.gabarit

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.BottomSheetDefaults
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.SheetValue
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.semantics.paneTitle
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp

/** What a sheet is laid on: thick glass, or the page's ground. */
enum class GSheetMaterial { Thick, Ground }

/** Set once at the root of the app, for every `GBottomSheet`. */
val LocalGSheetMaterial = staticCompositionLocalOf { GSheetMaterial.Thick }

/** A sheet from the bottom. `ground`: an opaque colour of its own; `dismissible` false: neither a swipe nor a touch beside closes it. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun GBottomSheet(onDismiss: () -> Unit, modifier: Modifier = Modifier, ground: Color = Color.Unspecified, handle: Boolean = false,
                 halfway: Boolean = false, dismissible: Boolean = true,
                 contentWindowInsets: @Composable () -> WindowInsets = { BottomSheetDefaults.windowInsets },
                 content: @Composable ColumnScope.() -> Unit) {
    val stays by rememberUpdatedState(!dismissible)
    val state = rememberModalBottomSheetState(skipPartiallyExpanded = !halfway, confirmValueChange = { !stays || it != SheetValue.Hidden })
    val own = ground != Color.Unspecified
    val shape = RoundedCornerShape(topStart = GRadius.glass, topEnd = GRadius.glass)
    val rim = when {
        !own -> G.colors.ink3
        ground.luminance() < 0.2f -> GPalette.graphite700
        else -> G.colors.border
    }
    val grip = @Composable {
        Box(Modifier.padding(top = 10.dp, bottom = 6.dp).size(width = 36.dp, height = 5.dp).background(rim, RoundedCornerShape(GRadius.pill)))
    }
    // The sheet moves its surface after the modifier it is given: a glass laid there would stay behind. It is laid
    // inside, under the handle and the system's insets too.
    val insets = contentWindowInsets()
    ModalBottomSheet(onDismissRequest = onDismiss, modifier = modifier, sheetState = state, containerColor = if (own) ground else Color.Transparent,
        contentColor = G.colors.textPrimary, tonalElevation = 0.dp, shape = shape,
        contentWindowInsets = if (own) contentWindowInsets else ({ WindowInsets(0) }), sheetGesturesEnabled = dismissible,
        dragHandle = if (own && handle) grip else null) {
        CompositionLocalProvider(LocalGInSheet provides true) {
            if (own) content()
            else Column(Modifier.fillMaxWidth().gSheetGround(shape).windowInsetsPadding(insets)) {
                if (handle) Box(Modifier.align(Alignment.CenterHorizontally)) { grip() }
                content()
            }
        }
    }
}

@Composable
private fun Modifier.gSheetGround(shape: Shape): Modifier = when (LocalGSheetMaterial.current) {
    GSheetMaterial.Ground -> clip(shape).gPageGround()
    GSheetMaterial.Thick -> gGlass(GGlassDensity.Thick, shape)
}

/** A `GBottomSheet` with its title and its cross. */
@Composable
fun GSheet(title: String, onDismiss: () -> Unit, summary: String? = null, closeTitle: String = LocalGWords.current.close, content: @Composable ColumnScope.() -> Unit) {
    GBottomSheet(onDismiss) {
        Column(Modifier.semantics { paneTitle = title }) {
            GSheetTitle(title, summary, closeTitle, onDismiss)
            content()
        }
    }
}
