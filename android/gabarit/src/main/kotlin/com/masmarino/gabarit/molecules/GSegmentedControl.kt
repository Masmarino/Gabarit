package com.masmarino.gabarit

import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.snap
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.wrapContentWidth
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.drawOutline
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.positionInParent
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import kotlin.math.roundToInt

/** Two to five short options in a capsule, the current one under a lens that slides from one to the other. */
@Composable
fun <T> GSegmentedControl(options: List<T>, selection: T, title: (T) -> String, onSelect: (T) -> Unit, modifier: Modifier = Modifier) {
    val colors = G.colors
    // On a phone, a capsule like the buttons around it; the shape of the flat controls elsewhere.
    val shape: Shape = if (gRealGlass()) CircleShape else RoundedCornerShape(GRadius.pill)
    val still = gReduceMotion()
    val places = remember { mutableStateMapOf<Int, SegmentPlace>() }
    val current = options.indexOf(selection).coerceAtLeast(0)
    val target = places[current]
    var placed by remember { mutableStateOf(false) }
    val spec = if (still || !placed) snap<Float>() else GMotion.bouncy()
    val x by animateFloatAsState(target?.x ?: 0f, spec, label = "lens")
    val width by animateFloatAsState(target?.width ?: 0f, spec, label = "lens")
    if (target != null) SideEffect { placed = true }
    val interactions = remember(options.size) { List(options.size) { MutableInteractionSource() } }
    val pressed = interactions.getOrNull(current)?.gPressed() == true
    val glow = rememberGPressGlow(pressed)
    val hollow = colors.glassHollow.let { it.copy(alpha = it.alpha * 0.5f) }
    val density = LocalDensity.current
    Box(modifier.fillMaxWidth().heightIn(min = GControlMetrics.touchTarget).gControlGlass(shape, false, thin = true, floats = false)
        .drawWithCache { val outline = shape.createOutline(size, layoutDirection, this); onDrawBehind { drawOutline(outline, hollow) } }
        .padding(3.dp)) {
        if (target != null) {
            Box(Modifier.matchParentSize().wrapContentWidth(Alignment.Start)) {
                Box(Modifier.offset { IntOffset(x.roundToInt(), 0) }.width(with(density) { width.toDp() }).fillMaxHeight()
                    .graphicsLayer { scaleX = glow.scale; scaleY = glow.scale }
                    .gSegmentLens(shape) { glow.light })
            }
        }
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(2.dp)) {
            options.forEachIndexed { i, option ->
                val chosen = i == current
                Box(
                    Modifier.weight(1f).heightIn(min = 38.dp)
                        .onGloballyPositioned { places[i] = SegmentPlace(it.positionInParent().x, it.size.width.toFloat()) }
                        .clip(shape)
                        .semantics { selected = chosen }
                        .clickable(interactions[i], indication = null, role = Role.RadioButton) { onSelect(option) }
                        .padding(horizontal = 8.dp),
                    contentAlignment = Alignment.Center,
                ) {
                    Text(title(option), style = G.type.callout.copy(fontWeight = if (chosen) FontWeight.SemiBold else FontWeight.Medium),
                        color = if (chosen) colors.ink else colors.ink2, maxLines = 1, overflow = TextOverflow.Ellipsis)
                }
            }
        }
    }
}

private class SegmentPlace(val x: Float, val width: Float)

@Composable
private fun Modifier.gSegmentLens(shape: Shape, light: () -> Float): Modifier {
    if (!gRealGlass()) return gFlatLens(shape, light = light)
    return gRealLens(shape, Color.White.copy(alpha = if (G.ground.mode == GGroundMode.LIGHT) 0.9f else 0.26f), light = light)
}
