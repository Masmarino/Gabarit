package com.masmarino.gabarit

import androidx.compose.animation.core.Animatable
import androidx.compose.foundation.IndicationNodeFactory
import androidx.compose.foundation.interaction.InteractionSource
import androidx.compose.foundation.interaction.PressInteraction
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.drawOutline
import androidx.compose.ui.graphics.drawscope.ContentDrawScope
import androidx.compose.ui.node.DelegatableNode
import androidx.compose.ui.node.DrawModifierNode
import kotlinx.coroutines.launch

/** A gallery draws what is below as held down, without a finger. */
internal val LocalGPressedPreview = staticCompositionLocalOf { false }

@Composable
internal fun InteractionSource.gPressed(): Boolean {
    val pressed by collectIsPressedAsState()
    return pressed || LocalGPressedPreview.current
}

@Immutable
internal data class GVeilIndication(val color: Color) : IndicationNodeFactory {
    override fun create(interactionSource: InteractionSource): DelegatableNode = GVeilNode(interactionSource, color)
}

private class GVeilNode(private val source: InteractionSource, private val color: Color) : Modifier.Node(), DrawModifierNode {
    private val strength = Animatable(0f)

    override fun onAttach() {
        coroutineScope.launch {
            source.interactions.collect { interaction ->
                when (interaction) {
                    is PressInteraction.Press -> launch { strength.animateTo(1f, GMotion.linear()) }
                    is PressInteraction.Release, is PressInteraction.Cancel -> launch { strength.animateTo(0f, GMotion.quick()) }
                }
            }
        }
    }

    override fun ContentDrawScope.draw() {
        drawContent()
        val value = strength.value
        if (value > 0f) drawRect(color.copy(alpha = color.alpha * value))
    }
}

@Composable
internal fun Modifier.gPressTrace(shape: Shape, pressed: Boolean, onInk: Boolean = false): Modifier {
    if (!pressed) return this
    val trace = if (onInk) Color.White.copy(alpha = 0.18f) else G.colors.ink.copy(alpha = 0.12f)
    return drawWithCache {
        val outline = shape.createOutline(size, layoutDirection, this)
        onDrawWithContent {
            drawContent()
            drawOutline(outline, trace)
        }
    }
}
