package com.masmarino.gabarit

import androidx.compose.runtime.compositionLocalOf
import androidx.compose.ui.graphics.compositeOver
import androidx.compose.ui.graphics.Shape
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.IntOffset
import kotlinx.coroutines.delay

// What Gabarit says back, as on the iPhone: badges, an empty page, placeholders while loading, the typing dots, passing
// messages (liquid glass: they float), an error's alert (a dialog: dense glass, its edge of light).

/** The states (success, warning, error, information), rather than the system's colours. */
enum class GTone {
    Success, Warning, Error, Info;

    /** The state's colour (a mark, a dot). */
    val base: Color
        @Composable get() = when (this) {
            Success -> G.colors.success
            Warning -> G.colors.warning
            Error -> G.colors.error
            Info -> G.colors.info
        }

    /** A badge's translucent ground in this state. */
    val tint: Color @Composable get() = base.copy(alpha = 0.14f)

    /** This state's text on the page: 4.5:1 at least. */
    val text: Color
        @Composable get() = when (this) {
            Success -> G.colors.successText
            Warning -> G.colors.warningText
            Error -> G.colors.errorText
            Info -> G.colors.infoText
        }

    /** A readable text on this state's tint. */
    val tintText: Color
        @Composable get() = when (this) {
            Success -> G.colors.successOnTint
            Warning -> G.colors.warningOnTint
            Error -> G.colors.errorOnTint
            Info -> G.colors.infoOnTint
        }
}

/** A Gabarit surface: flat, a fine rim (3.x's card and empty state; 4.0's panels are glass, `gGlass`). */
fun Modifier.gSurface(shape: RoundedCornerShape = RoundedCornerShape(GRadius.md), ground: Color, rim: Color): Modifier =
    background(ground, shape).border(1.dp, rim, shape)

/** What is inside already lies on a glass (a panel, a glass sheet): its cards draw none of their own (5.2, `gGlassCard`). */
val LocalGInGlass = compositionLocalOf { false }

/** A card of content glass, clipped to `shape` (5.2). `tint`: tinted; `ground`: opaque, for what floats. */
@Composable
fun Modifier.gGlassCard(shape: Shape = RoundedCornerShape(GRadius.md), tint: Color? = null, ground: Color? = null): Modifier = when {
    ground != null -> gCardDepth(shape).background(tint?.copy(alpha = 0.12f)?.compositeOver(ground) ?: ground, shape).clip(shape)
    // Never glass in glass: a veil of the ink.
    LocalGInGlass.current || LocalGOnGlass.current ->
        background((tint ?: G.colors.ink).copy(alpha = if (tint != null) 0.12f else 0.05f), shape).clip(shape)
    else -> gGlass(GGlassDensity.Regular, shape, GGlassShadow.Near)
        .then(if (tint != null) Modifier.background(tint.copy(alpha = 0.10f), shape) else Modifier).clip(shape)
}

/**
 * A small label, a capsule: a state's tint, or the hover's veil with no state; `icon` (the Mac's name) before it. 4.1:
 * on thin liquid glass, the state's tint over it (under 3.x grounds, the tint alone).
 */
@Composable
fun GBadge(title: String, icon: String? = null, tone: GTone? = null) {
    val shape = RoundedCornerShape(GRadius.pill)
    val glass = G.grounds == null
    // On glass, the ink (it holds on any ground) over the state's colour, a little stronger than its tint.
    val color = if (glass) (if (tone == null) G.colors.ink2 else G.colors.ink) else tone?.tintText ?: G.colors.textSecondary
    Row(Modifier.then(if (glass) Modifier.gControlGlass(shape, false, tone?.base?.copy(alpha = 0.24f) ?: Color.Transparent, thin = true, grow = false)
        else Modifier.background(tone?.tint ?: G.colors.hover, shape)).clip(shape).padding(horizontal = 9.dp, vertical = 2.dp),
        verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(4.dp)) {
        if (icon != null) GIcon(icon, size = 10f, color = color)
        Text(title, style = G.type.caption2.copy(fontWeight = FontWeight.SemiBold), color = color)
    }
}

/** An empty page: an icon in a framed square, a title, a sentence, and what to do (a primary button). */
@Composable
fun GEmptyState(icon: String, title: String, message: String, modifier: Modifier = Modifier, actionTitle: String? = null,
                actionIcon: String? = null, action: (() -> Unit)? = null) {
    val colors = G.colors
    Column(modifier.fillMaxSize().padding(24.dp), verticalArrangement = Arrangement.spacedBy(24.dp, Alignment.CenterVertically),
        horizontalAlignment = Alignment.CenterHorizontally) {
        Box(Modifier.size(80.dp).gGlass(GGlassDensity.Thin, RoundedCornerShape(GRadius.row)), contentAlignment = Alignment.Center) {
            GIcon(icon, size = 32f, weight = FontWeight.Light, color = colors.textSecondary)
        }
        Column(horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Text(title, style = G.type.title3, color = colors.textPrimary, textAlign = TextAlign.Center, modifier = Modifier.semantics { heading() })
            Text(message, style = G.type.subheadline, color = colors.textSecondary, textAlign = TextAlign.Center,
                modifier = Modifier.widthIn(max = 320.dp))
        }
        if (actionTitle != null && action != null) GButton(actionTitle, action, variant = GButtonVariant.Primary, icon = actionIcon)
    }
}

/** A placeholder while content loads: a soft shape with a slow shimmer (still when motion is reduced). */
@Composable
fun GSkeleton(modifier: Modifier = Modifier, height: Dp = 20.dp, cornerRadius: Dp = GRadius.md) {
    val colors = G.colors
    val still = gReduceMotion()
    val shape = RoundedCornerShape(cornerRadius)
    val phase = if (still) null else rememberInfiniteTransition(label = "skeleton")
        .animateFloat(1f, -1f, infiniteRepeatable(tween(1400, easing = LinearEasing)), label = "skeleton")
    val shimmer = colors.surface.copy(alpha = 0.6f)
    Box(modifier.fillMaxWidth().height(height).clip(shape).background(colors.track).clearAndSetSemantics {}
        .then(if (phase == null) Modifier else Modifier.drawWithContent {
            drawContent()
            val band = size.width * 0.6f
            val x = phase.value * size.width * 1.4f
            drawRect(Brush.horizontalGradient(listOf(Color.Transparent, shimmer, Color.Transparent), startX = x, endX = x + band))
        }))
}

/** Three dots that wave while an answer is being written. `label`: what a screen reader says. */
@Composable
fun GTypingDots(label: String) {
    val accent = G.colors.accent
    val still = gReduceMotion()
    val transition = rememberInfiniteTransition(label = "dots")
    val time by transition.animateFloat(0f, 1f, infiniteRepeatable(tween(1050, easing = LinearEasing), RepeatMode.Restart), label = "dots")
    Row(Modifier.height(12.dp).clearAndSetSemantics { contentDescription = label }, horizontalArrangement = Arrangement.spacedBy(4.dp),
        verticalAlignment = Alignment.CenterVertically) {
        repeat(3) { i ->
            val wave = if (still) 0f else ((kotlin.math.sin((time * 2 * Math.PI) - i * 0.9) + 1) / 2).toFloat()
            Box(Modifier.offset(y = (-3 * wave).dp).size(6.dp).background(accent.copy(alpha = 0.35f + 0.65f * wave), CircleShape))
        }
    }
}

// MARK: Passing messages

/** A passing message: a sentence and its icon (the Mac's name). */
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

/**
 * The state's passing message at the bottom of `content`: a pill of liquid glass (it floats), in the ink, said by
 * screen readers as it shows; it slides in (fades only with reduced motion), at Gabarit's pace (`GMotion.smooth()`).
 */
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

/** A plain alert for an error message: the title, the message, "OK". It shows while `message` is set. */
@Composable
fun GErrorAlert(title: String, message: String?, onDismiss: () -> Unit, ok: String = "OK") {
    if (message == null) return
    val colors = G.colors
    AlertDialog(onDismissRequest = onDismiss, containerColor = G.surfaceOpaque, shape = RoundedCornerShape(GRadius.glass),
        modifier = Modifier.border(gLiquidBorder(), RoundedCornerShape(GRadius.glass)),
        title = { Text(title, style = G.type.title3, color = colors.textPrimary) },
        text = { Text(message, style = G.type.body, color = colors.textSecondary) },
        confirmButton = { TextButton(onDismiss) { Text(ok, style = G.type.body.copy(fontWeight = FontWeight.SemiBold), color = colors.accentText) } })
}

/**
 * Gabarit's alert: the title (none if null or empty), the message (or `content`), its buttons (Gabarit's, ghost or primary) at the bottom, on
 * the opaque surface.
 */
@Composable
fun GAlert(title: String?, onDismiss: () -> Unit, confirm: @Composable () -> Unit, modifier: Modifier = Modifier, message: String? = null,
           dismiss: (@Composable () -> Unit)? = null, content: (@Composable ColumnScope.() -> Unit)? = null) {
    val colors = G.colors
    AlertDialog(onDismissRequest = onDismiss, confirmButton = confirm, modifier = modifier.border(gLiquidBorder(), RoundedCornerShape(GRadius.glass)),
        dismissButton = dismiss,
        containerColor = G.surfaceOpaque, shape = RoundedCornerShape(GRadius.glass), tonalElevation = 0.dp,
        title = if (title.isNullOrEmpty()) null else ({ Text(title, style = G.type.title3, color = colors.textPrimary) }),
        text = if (message == null && content == null) null else ({
            Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                if (message != null) Text(message, style = G.type.body, color = colors.textSecondary)
                content?.invoke(this)
            }
        }))
}

/** Something on its way: a fine rust ring turning; `progress`: how far it is (0 to 1), the ring filling up. */
@Composable
fun GSpinner(modifier: Modifier = Modifier, size: Dp = 20.dp, color: Color = G.colors.accent, progress: Float? = null) {
    if (progress == null) CircularProgressIndicator(modifier.size(size), color = color, strokeWidth = 2.dp, trackColor = Color.Transparent)
    else CircularProgressIndicator({ progress }, modifier.size(size), color = color, strokeWidth = 2.dp, trackColor = color.copy(alpha = 0.2f))
}

/** A progress bar: rust on the track; `progress` null: on its way, unknown how far. */
@Composable
fun GProgressBar(progress: Float?, modifier: Modifier = Modifier) {
    val colors = G.colors
    if (progress == null) LinearProgressIndicator(modifier.fillMaxWidth(), color = colors.accent, trackColor = colors.track, gapSize = 0.dp)
    else LinearProgressIndicator({ progress }, modifier.fillMaxWidth(), color = colors.accent, trackColor = colors.track, gapSize = 0.dp,
        drawStopIndicator = {})
}
