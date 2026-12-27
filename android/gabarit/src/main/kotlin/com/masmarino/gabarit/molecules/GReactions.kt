package com.masmarino.gabarit

import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.spring
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.TransformOrigin
import androidx.compose.ui.graphics.compositeOver
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.delay

/** A reaction in a thought's bubble, at a message's corner: three discs, the smaller two towards the message. It pops in after the others (`index`). */
@Composable
fun GReactionBubble(mine: Boolean, tailStart: Boolean, index: Int, modifier: Modifier = Modifier, key: Any? = Unit, content: @Composable () -> Unit) {
    val colors = G.colors
    val ground = (if (mine) colors.accent.copy(alpha = 0.85f) else colors.track).compositeOver(colors.surface)
    val shown = remember(key) { Animatable(0f) }
    LaunchedEffect(key) {
        delay(60L * index)
        shown.animateTo(1f, spring(dampingRatio = 0.55f, stiffness = 380f))
    }
    val corner = if (tailStart) Alignment.BottomStart else Alignment.BottomEnd
    val way = if (tailStart) -1 else 1
    Box(
        modifier.size(30.dp).graphicsLayer {
            val s = shown.value
            scaleX = s; scaleY = s
            alpha = s.coerceIn(0f, 1f)
            transformOrigin = TransformOrigin(if (tailStart) 0f else 1f, 1f)
        },
    ) {
        Box(Modifier.size(30.dp).shadow(2.dp, CircleShape).background(ground, CircleShape), contentAlignment = Alignment.Center) { content() }
        GDot(ground, Modifier.align(corner).offset(x = (3 * way).dp, y = 3.dp), size = 8.dp)
        GDot(ground, Modifier.align(corner).offset(x = (7 * way).dp, y = 8.dp), size = 4.dp)
    }
}

/** What floats over a lifted message (its reactions, its menu): a shadow, the opaque surface, a fine line. */
@Composable
fun Modifier.gFloatingSurface(shape: Shape): Modifier =
    shadow(12.dp, shape, ambientColor = Color.Black.copy(alpha = 0.25f), spotColor = Color.Black.copy(alpha = 0.25f))
        .background(G.surfaceOpaque, shape).border(0.5.dp, G.colors.hairline, shape).clip(shape)

/** One thing to choose in a reaction bar: it grows under the finger. `title`: said by screen readers; `selected`: one's own. */
@Composable
fun GReactionButton(title: String, onClick: () -> Unit, modifier: Modifier = Modifier, selected: Boolean = false, content: @Composable () -> Unit) {
    val source = remember { MutableInteractionSource() }
    val pressed by source.collectIsPressedAsState()
    val grown by animateFloatAsState(if (pressed) 1.3f else 1f, spring(dampingRatio = 0.6f, stiffness = 630f), label = "press")
    Box(modifier.size(42.dp, 44.dp).graphicsLayer { scaleX = grown; scaleY = grown }
        .clickable(source, null, role = Role.Button, onClick = onClick).semantics { contentDescription = title }, contentAlignment = Alignment.Center) {
        if (selected) Box(Modifier.size(42.dp).background(G.colors.accent.copy(alpha = 0.85f), CircleShape))
        content()
    }
}

/** The bar's last button: a plus that turns into a cross while more is `open`. */
@Composable
fun GReactionMoreButton(title: String, open: Boolean, modifier: Modifier = Modifier, onClick: () -> Unit) {
    val ink = G.colors.textPrimary
    GReactionButton(title, onClick, modifier) {
        val turn by animateFloatAsState(if (open) 45f else 0f, spring(dampingRatio = 0.7f, stiffness = 500f), label = "plus")
        Box(Modifier.size(32.dp).background(ink.copy(alpha = 0.1f), CircleShape), contentAlignment = Alignment.Center) {
            GIcon("plus", null, tint = ink.copy(alpha = 0.75f), modifier = Modifier.size(18.dp).graphicsLayer { rotationZ = turn })
        }
    }
}
