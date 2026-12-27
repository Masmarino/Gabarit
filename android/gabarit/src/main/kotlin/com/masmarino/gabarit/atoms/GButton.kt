package com.masmarino.gabarit

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.ProvideTextStyle
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp

/** Under `GButtonLook.Glass`, a primary button is drawn as `GlassProminent`, a secondary or ghost one as `Glass`. */
enum class GButtonVariant { Primary, Secondary, Ghost, Danger, Glass, GlassProminent }

/** A button. `compact` false: full height; `destructive`: a secondary or ghost button whose text is red. */
@Composable
fun GButton(
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    variant: GButtonVariant = GButtonVariant.Secondary,
    compact: Boolean = true,
    enabled: Boolean = true,
    destructive: Boolean = false,
    content: @Composable RowScope.() -> Unit,
) {
    val interaction = remember { MutableInteractionSource() }
    val pressed = interaction.gPressed()
    val face = if (gRealGlass()) gCapsuleFace(variant, pressed, destructive) else gGlassFace(variant, pressed, destructive)
    Row(
        modifier
            .alpha(if (enabled) 1f else GOpacity.disabled)
            .heightIn(min = if (compact) GControlMetrics.button else GControlMetrics.touchTarget)
            .then(face.ground)
            .clip(face.shape)
            .clickable(interaction, indication = null, enabled = enabled, role = Role.Button, onClick = onClick)
            .padding(horizontal = if (compact) 14.dp else 18.dp),
        horizontalArrangement = Arrangement.spacedBy(6.dp, Alignment.CenterHorizontally),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        CompositionLocalProvider(LocalContentColor provides face.ink) {
            ProvideTextStyle(G.type.body.copy(fontWeight = FontWeight.SemiBold, color = face.ink)) { content() }
        }
    }
}

private val SOFT = RoundedCornerShape(GRadius.pill)

private class GButtonFace(val ink: Color, val shape: Shape, val ground: Modifier)

@Composable
private fun gGlassFace(variant: GButtonVariant, pressed: Boolean, destructive: Boolean): GButtonFace {
    val colors = G.colors
    return when (variant) {
        GButtonVariant.Primary, GButtonVariant.GlassProminent -> {
            val tint = gProminent(colors.primary)
            GButtonFace(gInkOnTint(tint), SOFT, Modifier.gControlGlass(SOFT, pressed, tint))
        }
        GButtonVariant.Danger ->
            GButtonFace(gModeColors(G.isDark).onPrimary, SOFT, Modifier.gPressTrace(SOFT, pressed, onInk = true).clip(SOFT).background(gDangerGround(pressed), SOFT))
        GButtonVariant.Secondary, GButtonVariant.Ghost, GButtonVariant.Glass -> {
            // Where a red text would not be readable, the glass is veiled with red and the text keeps the ink.
            val veiled = destructive && !gHoldsOnGlass(colors.errorText)
            val tint = if (veiled) colors.error.copy(alpha = 0.24f) else Color.Transparent
            GButtonFace(if (destructive && !veiled) colors.errorText else colors.ink, SOFT, Modifier.gControlGlass(SOFT, pressed, tint))
        }
    }
}

@Composable
private fun gCapsuleFace(variant: GButtonVariant, pressed: Boolean, destructive: Boolean): GButtonFace {
    val colors = G.colors
    val capsule = Modifier.clip(CircleShape)
    val veil = if (pressed) colors.press else Color.Transparent
    return when (variant) {
        GButtonVariant.Primary, GButtonVariant.GlassProminent ->
            GButtonFace(colors.onPrimary, CircleShape, capsule.background(if (pressed) colors.primaryHover else colors.primary).gGlassLight(CircleShape))
        GButtonVariant.Danger ->
            GButtonFace(gModeColors(G.isDark).onPrimary, CircleShape, capsule.background(gDangerGround(pressed)).gGlassLight(CircleShape))
        GButtonVariant.Ghost -> GButtonFace(if (destructive) colors.errorText else colors.textSecondary, CircleShape, capsule.background(veil))
        GButtonVariant.Secondary, GButtonVariant.Glass ->
            GButtonFace(if (destructive) colors.errorText else colors.textPrimary, CircleShape,
                Modifier.gRealLiquidGlass(CircleShape, shadow = false).clip(CircleShape).background(veil))
    }
}

@Composable
private fun gDangerGround(pressed: Boolean): Color = if (pressed) lerp(G.colors.error, Color.Black, 0.18f) else G.colors.error

/** A text button, an icon before it if `icon`. */
@Composable
fun GButton(
    title: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    variant: GButtonVariant = GButtonVariant.Secondary,
    icon: String? = null,
    compact: Boolean = true,
    enabled: Boolean = true,
    destructive: Boolean = false,
) = GButton(onClick, modifier, variant, compact, enabled, destructive) {
    if (icon != null) GIcon(icon, size = 15f)
    if (gRealGlass())
        Text(title, Modifier.padding(vertical = if (compact) 3.dp else 8.dp), textAlign = TextAlign.Center)
    else Text(title, maxLines = 1, overflow = TextOverflow.Ellipsis)
}

/** A sheet's main button: full width, full height. */
@Composable
fun GSheetButton(title: String, onClick: () -> Unit, variant: GButtonVariant = GButtonVariant.Primary, enabled: Boolean = true,
                 destructive: Boolean = false) =
    GButton(title, onClick, Modifier.fillMaxWidth(), variant, compact = false, enabled = enabled, destructive = destructive)
