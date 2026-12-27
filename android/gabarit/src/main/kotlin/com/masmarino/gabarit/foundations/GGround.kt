package com.masmarino.gabarit

import androidx.compose.ui.graphics.Paint
import androidx.compose.animation.Crossfade
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.composed
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.BlendMode
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.drawscope.clipRect
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.positionInWindow
import androidx.compose.ui.unit.toSize

@Stable
internal class GGroundScene {
    var image by mutableStateOf<ImageBitmap?>(null)
    var blurred by mutableStateOf<ImageBitmap?>(null)
    var tone by mutableStateOf<GGroundTone?>(null)
    var origin by mutableStateOf(Offset.Zero)
    var size by mutableStateOf(Size.Zero)
}

private const val FADE_START = 0.72f

internal val LocalGGroundScene = staticCompositionLocalOf<GGroundScene?> { null }

/** The ground under a whole screen, bars included: the theme's, or a photo under its veil. */
@Composable
fun GGround(modifier: Modifier = Modifier, image: ImageBitmap? = null, content: @Composable BoxScope.() -> Unit) {
    val scene = remember { GGroundScene() }
    val blurred = rememberGGroundBlur(image)
    val spec = G.ground
    val tone = remember(blurred, spec) { blurred?.let { gPhotoTone(spec, it) } }
    scene.image = image
    scene.blurred = blurred
    scene.tone = tone
    val veil = tone?.let { spec.glass.copy(alpha = it.veil) } ?: G.colors.groundVeil
    Box(modifier.onGloballyPositioned { scene.origin = it.positionInWindow(); scene.size = it.size.toSize() }) {
        Crossfade(spec to image, Modifier.matchParentSize(), animationSpec = GMotion.ground<Float>(), label = "ground") { (shownSpec, shownImage) ->
            Box(Modifier.fillMaxSize().drawBehind {
                drawGround(shownSpec, shownImage, veil = if (shownImage == image) veil else Color.Transparent, page = size)
            })
        }
        CompositionLocalProvider(LocalGGroundScene provides scene) { content() }
    }
}

/** The ground behind this view, placed as it lies under the whole window: neighbouring views show one ground. */
fun Modifier.gGround(): Modifier = composed {
    val painter = rememberGGroundPainter()
    val position = remember { GPosition() }
    followsPosition(position).drawBehind { painter.paint(this, position.value, blurred = false) }
}

fun Modifier.gPageGround(): Modifier = gGround()

internal fun Modifier.gGroundFade(): Modifier = composed {
    val painter = rememberGGroundPainter()
    val position = remember { GPosition() }
    followsPosition(position).drawBehind {
        val canvas = drawContext.canvas
        canvas.saveLayer(Rect(Offset.Zero, size), Paint())
        clipRect { painter.paint(this, position.value, blurred = false) }
        drawRect(Brush.verticalGradient(0f to Color.Black, FADE_START to Color.Black, 1f to Color.Transparent), blendMode = BlendMode.DstIn)
        canvas.restore()
    }
}

/** Where a view lies in the window: read while drawing, so that it redraws without recomposing. */
@Stable
internal class GPosition {
    var value by mutableStateOf(Offset.Zero)
}

internal fun Modifier.followsPosition(position: GPosition): Modifier = onGloballyPositioned { position.value = it.positionInWindow() }
