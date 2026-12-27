package com.masmarino.gabarit

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.compositeOver
import androidx.compose.ui.graphics.lerp

private const val TRACK_VEIL = 0.14f
private const val AMBIENCE_SURFACE_STEP = 0.02f
private const val AMBIENCE_HAIRLINE_STEP = 0.14f

internal fun gModeColors(dark: Boolean): GColors = if (dark) GDarkColors else GLightColors

internal fun gColorsOn(base: GColors, spec: GGroundSpec, tone: GGroundTone, custom: Boolean): GColors {
    val glassed = base.withGlassOf(spec, tone)
    if (!custom) return glassed
    val inked = glassed.copy(textPrimary = glassed.ink, textSecondary = glassed.ink2, textDiscret = glassed.ink3)
    return if (spec.isAmbience) inked.withAmbienceSurfaces(spec) else inked
}

private fun GColors.withGlassOf(spec: GGroundSpec, tone: GGroundTone): GColors {
    val kind = spec.kind.values
    fun white(alpha: Float) = Color.White.copy(alpha = alpha)
    fun glass(alpha: Float) = spec.glass.copy(alpha = alpha)
    fun shade(alpha: Float) = tone.shade.copy(alpha = alpha)
    return copy(
        track = tone.ink.copy(alpha = TRACK_VEIL),
        ink = tone.ink, ink2 = tone.ink.copy(alpha = tone.ink2), ink3 = tone.ink.copy(alpha = tone.ink3),
        groundVeil = glass(tone.veil),
        glassThin = glass(kind.thin), glassRegular = glass(kind.regular), glassThick = glass(kind.thick), glassLiquid = white(tone.liquid),
        glassRim = white(kind.rim), glassRimEdge = white(kind.rimEdge),
        liquidRim = white(kind.liquidRim), liquidRimSoft = white(kind.liquidRimSoft),
        glassRimTop = white(kind.rimTop), glassRimBottom = white(kind.rimBottom), glassSheen = white(kind.sheen),
        liquidRimTop = white(kind.liquidRimTop), liquidRimBottom = white(kind.liquidRimBottom), liquidSheen = white(kind.liquidSheen),
        glassShadow = shade(kind.shadow), glassShadowNear = shade(kind.shadowNear),
        liquidShadow = shade(kind.liquidShadow), glassHollow = shade(kind.hollow),
    )
}

private fun GColors.withAmbienceSurfaces(spec: GGroundSpec): GColors {
    val seen = groundVeil.compositeOver(spec.middle).copy(alpha = 1f)
    val solidInk = ink.copy(alpha = 1f)
    return copy(background = seen, sidebar = seen, surface = lerp(seen, solidInk, AMBIENCE_SURFACE_STEP),
        hairline = lerp(seen, solidInk, AMBIENCE_HAIRLINE_STEP))
}

internal fun GColors.withAccent(tone: GAccentTone): GColors = copy(
    accent = tone.accent, accentText = tone.accentText, selectedFill = tone.accent.copy(alpha = tone.selected),
    primary = tone.accent, primaryHover = lerp(tone.accent, tone.onAccent, 0.15f), onPrimary = tone.onAccent,
)
