package com.masmarino.gabarit

import android.view.View
import android.view.Window
import android.view.WindowManager
import androidx.activity.compose.BackHandler
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.AnimationVector1D
import androidx.compose.animation.core.animateDpAsState
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.tween
import androidx.compose.foundation.ScrollState
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBars
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.BlendMode
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.CompositingStrategy
import androidx.compose.ui.graphics.TransformOrigin
import androidx.compose.ui.graphics.drawscope.translate
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.positionInRoot
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.DialogWindowProvider
import kotlin.math.roundToInt
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

/** An action under a lifted message. `mirrored`: its icon turned the other way. `detail`: a short word before the icon (the time left). */
@Immutable
class GSpotlightAction(val title: String, val icon: String, val destructive: Boolean = false, val mirrored: Boolean = false, val detail: String? = null,
                       val onClick: () -> Unit)

/** Whether a `GMessageSpotlight` shows its panel (more reactions), and how to leave it. */
@Stable
class GSpotlightState {
    var panelOpen by mutableStateOf(false)
    internal var leave: ((() -> Unit)?) -> Unit = { it?.invoke() }

    /** Fades away, then does `then`. Only the first call counts. */
    fun dismiss(then: (() -> Unit)? = null) = leave(then)
}

private val gliding = spring<Float>(dampingRatio = 0.82f, stiffness = 300f)
private val MENU_WIDTH = 250.dp
private val ACTION_HEIGHT = 48.dp
private val LINE = 0.5.dp
private val PANEL_HEIGHT = 360.dp
private val CORNERS = RoundedCornerShape(22.dp)

/** A message lifted by a long press, in a dialog: `bar` above it, its actions under it. `panel`: what `state.panelOpen` raises. */
@Composable
fun GMessageSpotlight(frame: Rect, trailing: Boolean, actions: List<GSpotlightAction>, closeTitle: String, onDismiss: () -> Unit, state: GSpotlightState,
                      barWidth: Dp = 0.dp, bar: (@Composable (Modifier) -> Unit)? = null, panel: @Composable () -> Unit = {}, message: @Composable () -> Unit) {
    val view = LocalView.current
    val density = LocalDensity.current
    val backdrop = rememberBlurredBackdrop(view, density)
    val shown = rememberSpotlightReveal(state, backdrop, onDismiss)
    val leave = state.leave
    BackHandler { if (state.panelOpen) state.panelOpen = false else leave(null) }

    BoxWithConstraints(Modifier.fillMaxSize()) {
        val s = shown.value
        val origin = remember { mutableStateOf(Offset.Zero) }
        val held = frame.translate(-origin.value)
        val margin = with(density) { 8.dp.toPx() }
        val gap = with(density) { 10.dp.toPx() }
        val barHeight = if (bar != null) with(density) { 56.dp.toPx() } else -gap
        val bottomInset = WindowInsets.navigationBars.getBottom(density)
        val panelRoom = if (state.panelOpen) with(density) { PANEL_HEIGHT.toPx() } + margin else 0f
        val menuFull = with(density) { actions.size * ACTION_HEIGHT.toPx() + (actions.size - 1).coerceAtLeast(0) * LINE.toPx() }
        val place = gSpotlightPlace(
            zoneTop = WindowInsets.statusBars.getTop(density) + margin, zoneBottom = constraints.maxHeight - bottomInset - panelRoom - margin,
            bar = barHeight, gap = gap, menu = menuFull, messageTop = held.top, message = held.height, panelOpen = state.panelOpen,
            keep = with(density) { 88.dp.toPx() },
        )
        val start by animateFloatAsState(place.top, gliding, label = "spotlight")
        val messageY = start + barHeight + gap
        fun side(width: Dp): Int = with(density) {
            val w = width.toPx()
            gSpotlightLeft(if (trailing) held.right - w else held.left, w, constraints.maxWidth.toFloat(), 12.dp.toPx()).roundToInt()
        }

        Box(Modifier.fillMaxSize().onGloballyPositioned {
            val here = IntArray(2).also(view::getLocationOnScreen)
            origin.value = it.positionInRoot() + Offset(here[0].toFloat(), here[1].toFloat())
        }) {
            Box(Modifier.fillMaxSize().graphicsLayer { alpha = s.coerceIn(0f, 1f) }.background(Color.Black.copy(alpha = if (backdrop != null) 0.14f else 0.38f))
                .clickable(interactionSource = null, indication = null, onClickLabel = closeTitle) { leave(null) })
            LiftedMessage(held, place, trailing, s, held.top + (messageY - held.top) * s, message)
            if (bar != null) bar(Modifier.offset { IntOffset(side(barWidth), start.roundToInt()) }.unfolding(s, trailing, fromTop = false))

            val menuShown by animateFloatAsState(if (state.panelOpen) 0f else 1f, gliding, label = "menu")
            Column(
                Modifier.offset { IntOffset(side(MENU_WIDTH), (messageY + place.messageHeight + gap).roundToInt()) }
                    .width(MENU_WIDTH).height(with(density) { place.menuHeight.toDp() })
                    .unfolding(if (state.panelOpen) 0f else s * menuShown, trailing, fromTop = true)
                    .gFloatingSurface(CORNERS)
                    .verticalScroll(rememberScrollState(), enabled = place.menuHeight < menuFull),
            ) { SpotlightMenu(actions, enabled = !state.panelOpen) { leave(it.onClick) } }

            SpotlightPanel(state.panelOpen, with(density) { bottomInset.toDp() }, panel)
        }
    }
}

private class BlurredBackdrop(private val window: Window, private val density: Float) {
    fun prepare() = window.addFlags(WindowManager.LayoutParams.FLAG_BLUR_BEHIND)

    suspend fun rise() {
        for (step in 1..6) {
            set((step * 10 * density / 2.6f).roundToInt())
            delay(16)
        }
    }

    fun clear() = set(0)

    private fun set(radius: Int) {
        window.attributes = window.attributes.apply { blurBehindRadius = radius }
    }
}

@Composable
private fun rememberBlurredBackdrop(view: View, density: Density): BlurredBackdrop? {
    val window = remember(view) { generateSequence(view.parent) { it.parent }.filterIsInstance<DialogWindowProvider>().firstOrNull()?.window }
    val backdrop = remember(window) { window?.takeIf { it.windowManager?.isCrossWindowBlurEnabled == true }?.let { BlurredBackdrop(it, density.density) } }
    LaunchedEffect(window) {
        window ?: return@LaunchedEffect
        window.setWindowAnimations(0)
        window.clearFlags(WindowManager.LayoutParams.FLAG_DIM_BEHIND)
        window.setDimAmount(0f)
        backdrop?.prepare()
    }
    return backdrop
}

@Composable
private fun rememberSpotlightReveal(state: GSpotlightState, backdrop: BlurredBackdrop?, onDismiss: () -> Unit): Animatable<Float, AnimationVector1D> {
    val haptic = LocalHapticFeedback.current
    val scope = rememberCoroutineScope()
    val shown = remember { Animatable(0f) }
    var left by remember { mutableStateOf(false) }
    val dismiss by rememberUpdatedState(onDismiss)
    LaunchedEffect(Unit) {
        haptic.performHapticFeedback(HapticFeedbackType.LongPress)
        launch { shown.animateTo(1f, spring(dampingRatio = 0.78f, stiffness = 280f)) }
        backdrop?.rise()
    }
    state.leave = { then ->
        if (!left) {
            left = true
            state.panelOpen = false
            scope.launch {
                backdrop?.clear()
                shown.animateTo(0f, tween(120))
                dismiss()
                then?.invoke()
            }
        }
    }
    return shown
}

private fun Modifier.unfolding(share: Float, trailing: Boolean, fromTop: Boolean): Modifier = graphicsLayer {
    scaleX = 0.4f + 0.6f * share
    scaleY = scaleX
    alpha = share.coerceIn(0f, 1f)
    transformOrigin = TransformOrigin(if (trailing) 1f else 0f, if (fromTop) 0f else 1f)
}

@Composable
private fun LiftedMessage(held: Rect, place: GSpotlightPlace, trailing: Boolean, share: Float, y: Float, message: @Composable () -> Unit) {
    val density = LocalDensity.current
    val align = if (trailing) Alignment.TopEnd else Alignment.TopStart
    val seen = if (place.cut) held.height + (place.messageHeight - held.height) * share.coerceIn(0f, 1f) else held.height
    val width = with(density) { held.width.toDp() }
    Box(
        Modifier.offset { IntOffset(held.left.roundToInt(), y.roundToInt()) }
            .size(width, with(density) { seen.toDp() })
            .graphicsLayer {
                scaleX = 1f + 0.03f * share
                scaleY = scaleX
                transformOrigin = TransformOrigin(if (trailing) 1f else 0f, 0.5f)
                shadowElevation = 14.dp.toPx() * share.coerceIn(0f, 1f)
                shape = RoundedCornerShape(18.dp)
                clip = false
            },
        contentAlignment = align,
    ) {
        if (place.cut) {
            val scroll = rememberScrollState()
            Box(Modifier.fillMaxSize().fadingEdges(scroll).verticalScroll(scroll), contentAlignment = align) {
                Box(Modifier.size(width, with(density) { held.height.toDp() }), contentAlignment = align) { message() }
            }
        } else message()
    }
}

private fun Modifier.fadingEdges(scroll: ScrollState): Modifier =
    graphicsLayer { compositingStrategy = CompositingStrategy.Offscreen }.drawWithContent {
        val fade = 36.dp.toPx()
        drawContent()
        if (scroll.value > 0) drawRect(Brush.verticalGradient(listOf(Color.Transparent, Color.Black), 0f, fade),
            size = Size(size.width, fade), blendMode = BlendMode.DstIn)
        if (scroll.value < scroll.maxValue) drawRect(Brush.verticalGradient(listOf(Color.Black, Color.Transparent), size.height - fade, size.height),
            topLeft = Offset(0f, size.height - fade), size = Size(size.width, fade), blendMode = BlendMode.DstIn)
    }

private const val DETAIL_OPACITY = 0.75f

@Composable
private fun SpotlightMenu(actions: List<GSpotlightAction>, enabled: Boolean, onChoose: (GSpotlightAction) -> Unit) {
    actions.forEachIndexed { index, action ->
        val ink = if (action.destructive) G.colors.error else G.colors.textPrimary
        Row(Modifier.fillMaxWidth().height(ACTION_HEIGHT).clickable(enabled = enabled, role = Role.Button) { onChoose(action) }
            .padding(horizontal = 16.dp), verticalAlignment = Alignment.CenterVertically) {
            Text(action.title, style = G.type.body, color = ink, modifier = Modifier.weight(1f))
            action.detail?.let {
                Text(it, style = G.type.footnote.copy(fontFeatureSettings = "tnum"), color = ink.copy(alpha = DETAIL_OPACITY), modifier = Modifier.padding(end = 10.dp))
            }
            GIcon(action.icon, null, tint = ink, modifier = Modifier.size(20.dp).graphicsLayer { if (action.mirrored) scaleX = -1f })
        }
        if (index < actions.size - 1) Box(Modifier.fillMaxWidth().height(LINE).background(G.colors.hairline))
    }
}

@Composable
private fun BoxScope.SpotlightPanel(open: Boolean, bottomInset: Dp, content: @Composable () -> Unit) {
    val away = 420.dp
    val drop by animateDpAsState(if (open) 0.dp else away, spring(dampingRatio = 0.82f, stiffness = 300f), label = "panel")
    if (open || drop < away) {
        Box(Modifier.align(Alignment.BottomCenter).offset(y = drop).padding(start = 8.dp, end = 8.dp, bottom = bottomInset + 8.dp)
            .fillMaxWidth().height(PANEL_HEIGHT).gFloatingSurface(CORNERS)) { content() }
    }
}
