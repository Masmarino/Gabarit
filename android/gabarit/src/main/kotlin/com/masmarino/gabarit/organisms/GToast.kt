package com.masmarino.gabarit

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.delay

/** A passing message and its icon. */
data class GToast(val text: String, val icon: String, val id: Long = System.nanoTime())

/** A screen's passing messages: one at a time, gone after a few seconds. Shown by `GToastHost`. */
@Stable
class GToastState {
    var current: GToast? by mutableStateOf(null)
        private set

    fun show(text: String, icon: String) {
        current = GToast(text, icon)
    }

    fun dismiss() {
        current = null
    }
}

@Composable
fun rememberGToastState(): GToastState = remember { GToastState() }

/** Shows the state's passing message at the bottom of `content`. */
@Composable
fun GToastHost(state: GToastState, modifier: Modifier = Modifier, durationMillis: Long = 2500, content: @Composable BoxScope.() -> Unit) {
    val colors = G.colors
    val still = gReduceMotion()
    val toast = state.current
    LaunchedEffect(toast?.id) {
        if (toast != null) {
            delay(durationMillis)
            state.dismiss()
        }
    }
    Box(modifier) {
        content()
        AnimatedVisibility(toast != null, Modifier.align(Alignment.BottomCenter).padding(bottom = 32.dp),
            enter = if (still) fadeIn(GMotion.smooth<Float>()) else fadeIn(GMotion.smooth<Float>()) + slideInVertically(GMotion.pane<IntOffset>()) { it },
            exit = if (still) fadeOut(GMotion.quick<Float>()) else fadeOut(GMotion.quick<Float>()) + slideOutVertically(GMotion.smooth<IntOffset>()) { it }) {
            val shown = toast ?: return@AnimatedVisibility
            Row(Modifier.gLiquidGlass(RoundedCornerShape(GRadius.pill))
                .padding(horizontal = 20.dp, vertical = 12.dp).semantics { liveRegion = LiveRegionMode.Polite },
                verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                GIcon(shown.icon, size = 15f, color = colors.ink)
                Text(shown.text, style = G.type.subheadline.copy(fontWeight = FontWeight.Medium), color = colors.ink)
            }
        }
    }
}
