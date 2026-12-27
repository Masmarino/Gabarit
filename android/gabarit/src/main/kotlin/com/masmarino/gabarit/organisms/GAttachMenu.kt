package com.masmarino.gabarit

import androidx.activity.compose.BackHandler
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.gestures.detectVerticalDragGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.TransformOrigin
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

@Immutable
class GAttachItem(val icon: String, val title: String, val onClick: () -> Unit)

/** What a message's plus unfolds over the conversation. `scope`: where the chosen action runs, as it outlives the menu. */
@Composable
fun GAttachMenu(items: List<GAttachItem>, closeTitle: String, onDismiss: () -> Unit, modifier: Modifier = Modifier, backdrop: GBackdrop? = null,
                scope: CoroutineScope = rememberCoroutineScope()) {
    val colors = G.colors
    val opening = remember { Animatable(0f) }
    val shown = remember(items.size) { List(items.size) { Animatable(0f) } }
    val haptic = LocalHapticFeedback.current
    LaunchedEffect(Unit) {
        haptic.performHapticFeedback(HapticFeedbackType.ContextClick)
        launch { opening.animateTo(1f, spring(dampingRatio = 0.78f, stiffness = 420f)) }
        shown.reversed().forEachIndexed { rank, a ->
            launch {
                delay(30L * rank)
                a.animateTo(1f, spring(dampingRatio = 0.72f, stiffness = 380f))
            }
        }
    }
    // Once only: a second touch during the animation would do the chosen action again.
    var folding by remember { mutableStateOf(false) }
    fun fold(then: (() -> Unit)? = null) {
        if (folding) return
        folding = true
        scope.launch {
            val ends = shown.map { a -> launch { a.animateTo(0f, tween(160)) } } + launch { opening.animateTo(0f, tween(180)) }
            ends.forEach { it.join() }
            onDismiss()
            then?.invoke()
        }
    }
    BackHandler { fold() }
    Box(
        modifier.fillMaxSize().background(Color.Black.copy(alpha = 0.18f * opening.value))
            .pointerInput(Unit) { detectTapGestures { fold() } }
            .pointerInput(Unit) {
                var pulled = 0f
                detectVerticalDragGestures(onDragStart = { pulled = 0f }, onDragEnd = { if (pulled > 120f) fold() }) { _, d -> pulled += d }
            },
    ) {
        Column(Modifier.align(Alignment.BottomStart).padding(start = 10.dp, bottom = 8.dp), verticalArrangement = Arrangement.spacedBy(14.dp)) {
            items.forEachIndexed { index, item ->
                val rank = items.size - index
                val a = shown[index].value
                Row(
                    Modifier.graphicsLayer {
                        alpha = a.coerceIn(0f, 1f)
                        scaleX = 0.3f + 0.7f * a
                        scaleY = 0.3f + 0.7f * a
                        translationY = (1f - a) * rank * 64.dp.toPx()
                        transformOrigin = TransformOrigin(0f, 1f)
                    }.clip(RoundedCornerShape(28.dp)).clickable(role = Role.Button) { fold(item.onClick) }.padding(end = 16.dp),
                    verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(14.dp),
                ) {
                    Box(Modifier.size(48.dp).gLiquidGlass(CircleShape, backdrop), contentAlignment = Alignment.Center) {
                        GIcon(item.icon, null, tint = colors.ink, modifier = Modifier.size(24.dp))
                    }
                    Text(item.title, style = G.type.title3.copy(fontWeight = FontWeight.SemiBold), color = colors.textPrimary)
                }
            }
            Box(Modifier.size(40.dp), contentAlignment = Alignment.Center) {
                GAttachButton(closeTitle, 36.dp, Modifier.graphicsLayer { rotationZ = 45f * opening.value }, backdrop, 7.dp) { fold() }
            }
        }
    }
}

/** The plus beside a message's field, on liquid glass, that opens a `GAttachMenu`. */
@Composable
fun GAttachButton(title: String, size: Dp, modifier: Modifier = Modifier, backdrop: GBackdrop? = null, inset: Dp = 10.dp, onClick: () -> Unit) {
    GIcon("plus", title, tint = G.colors.textSecondary, modifier = Modifier.size(size).then(modifier).gLiquidGlass(CircleShape, backdrop, keepGlass = true)
        .clip(CircleShape).clickable(role = Role.Button, onClick = onClick).padding(inset))
}
