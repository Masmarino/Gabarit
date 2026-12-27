package com.masmarino.gabarit

import androidx.compose.runtime.Composable
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.graphics.layer.GraphicsLayer
import androidx.compose.ui.graphics.layer.drawLayer
import androidx.compose.ui.graphics.nativeCanvas
import androidx.compose.ui.graphics.rememberGraphicsLayer

/** What scrolls under a liquid glass: marked by [gBackdropSource], given to [gLiquidGlass], which must lie outside it. */
@Stable
class GBackdrop internal constructor(internal val layer: GraphicsLayer) {
    internal val position = GPosition()
    internal var recorded by mutableStateOf(false)
}

@Composable
fun rememberGBackdrop(): GBackdrop {
    val layer = rememberGraphicsLayer()
    return remember(layer) { GBackdrop(layer) }
}

/** What this view draws also shows through the glass given `backdrop`, on a GPU canvas. */
fun Modifier.gBackdropSource(backdrop: GBackdrop): Modifier =
    followsPosition(backdrop.position).drawWithContent {
        if (!drawContext.canvas.nativeCanvas.isHardwareAccelerated) {
            drawContent()
            return@drawWithContent
        }
        backdrop.layer.record { this@drawWithContent.drawContent() }
        backdrop.recorded = true
        drawLayer(backdrop.layer)
    }
