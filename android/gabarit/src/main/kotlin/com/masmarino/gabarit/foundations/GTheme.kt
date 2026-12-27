package com.masmarino.gabarit

import androidx.compose.foundation.LocalIndication
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.ReadOnlyComposable
import androidx.compose.runtime.remember
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.compositeOver
import androidx.compose.ui.text.font.FontFamily

/** The current theme's tokens: `G.colors.surface`, `G.type.body`, `G.ground`. */
object G {
    val colors: GColors @Composable @ReadOnlyComposable get() = LocalColors.current
    val type: GTypography @Composable @ReadOnlyComposable get() = LocalTypography.current
    val isDark: Boolean @Composable @ReadOnlyComposable get() = LocalDark.current
    val ground: GGroundSpec @Composable @ReadOnlyComposable get() = LocalGround.current
    val groundTone: GGroundTone @Composable @ReadOnlyComposable get() = LocalGroundTone.current

    /** The roles of the ground's or the theme's own accent; null: Gabarit's. */
    val accentTone: GAccentTone? @Composable @ReadOnlyComposable get() = LocalAccentTone.current
    val onAccent: Color @Composable @ReadOnlyComposable get() = LocalAccentTone.current?.onAccent ?: Color.White
    val reduceTransparency: Boolean @Composable @ReadOnlyComposable get() = LocalReduceTransparency.current
    val highContrast: Boolean @Composable @ReadOnlyComposable get() = LocalHighContrast.current

    /** Opaque, for what lies in a window of its own: a menu, a dialog, a sheet. */
    val surfaceOpaque: Color
        @Composable @ReadOnlyComposable get() = LocalColors.current.glassThick.compositeOver(LocalGround.current.middle)

    val backgroundOpaque: Color
        @Composable @ReadOnlyComposable get() = LocalColors.current.groundVeil.compositeOver(LocalGround.current.middle)
}

private val LocalColors = staticCompositionLocalOf { GLightColors }
private val LocalTypography = staticCompositionLocalOf { GTypography() }
private val LocalDark = staticCompositionLocalOf { false }
private val LocalGround = staticCompositionLocalOf { GGrounds.light }
private val LocalGroundTone = staticCompositionLocalOf { GGroundTones.light }
private val LocalAccentTone = staticCompositionLocalOf<GAccentTone?> { null }
private val LocalReduceTransparency = staticCompositionLocalOf { false }
private val LocalHighContrast = staticCompositionLocalOf { false }

/** At the root of each screen. A [ground] decides whether the appearance is dark; [accent] replaces the ground's own. */
@Composable
fun GTheme(
    dark: Boolean = isSystemInDarkTheme(),
    ground: GGroundSpec? = null,
    reduceTransparency: Boolean = gSystemReduceTransparency(),
    highContrast: Boolean = gSystemHighContrast(),
    accent: Color? = null,
    type: GTypography? = null,
    content: @Composable () -> Unit,
) = GScheme(dark, ground, reduceTransparency, highContrast, accent, type, content)

/** A part of a screen always light or always dark: what is not given comes from the theme around it. */
@Composable
fun GScheme(
    dark: Boolean,
    ground: GGroundSpec? = null,
    reduceTransparency: Boolean = LocalReduceTransparency.current,
    highContrast: Boolean = LocalHighContrast.current,
    accent: Color? = null,
    type: GTypography? = null,
    content: @Composable () -> Unit,
) {
    val spec = ground ?: if (dark) GGrounds.dark else GGrounds.light
    val tone = remember(spec) { gToneOf(spec) }
    val isDark = if (ground != null) spec.mode == GGroundMode.DARK else dark
    val accentColor = accent ?: spec.accent ?: LocalAccentTone.current?.accent
    val accentTone = remember(spec, tone, accentColor) { accentColor?.let { spec.accentToneOn(tone, it) } }
    val mode = gModeColors(isDark)
    val grounded = gColorsOn(mode, spec, tone, custom = ground != null)
    val colors = accentTone?.let(grounded::withAccent) ?: grounded
    val texts = type ?: LocalTypography.current
    CompositionLocalProvider(
        LocalColors provides colors, LocalTypography provides texts, LocalDark provides isDark,
        LocalGround provides spec, LocalGroundTone provides tone, LocalAccentTone provides accentTone,
        LocalReduceTransparency provides reduceTransparency, LocalHighContrast provides highContrast,
    ) {
        val surface = colors.glassThick.compositeOver(spec.middle)
        MaterialTheme(gMaterialColors(isDark, colors, surface, onError = mode.onPrimary), typography = gMaterialType(texts)) {
            // MaterialTheme provides its own ripple: the veil is provided inside it.
            CompositionLocalProvider(LocalIndication provides GVeilIndication(colors.press), content = content)
        }
    }
}

/** These text styles in other families; the sizes, the weights and the monospaced family stay. */
fun GTypography.withFamilies(text: FontFamily, display: FontFamily = text): GTypography = copy(
    largeTitle = largeTitle.copy(fontFamily = display), title = title.copy(fontFamily = display),
    title2 = title2.copy(fontFamily = display), title3 = title3.copy(fontFamily = display),
    headline = headline.copy(fontFamily = text), subheadline = subheadline.copy(fontFamily = text),
    body = body.copy(fontFamily = text), callout = callout.copy(fontFamily = text),
    footnote = footnote.copy(fontFamily = text), caption = caption.copy(fontFamily = text),
    caption2 = caption2.copy(fontFamily = text), display = this.display.copy(fontFamily = display),
)
