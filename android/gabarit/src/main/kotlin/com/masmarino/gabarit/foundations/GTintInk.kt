package com.masmarino.gabarit

import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.compositeOver

internal fun gProminent(color: Color): Color = color.copy(alpha = GGlassValues.controlProminent)

/** The ink on a control tinted `tint`: the accent's own on the accent, else white where it holds, else whichever holds best. */
@Composable
internal fun gInkOnTint(tint: Color): Color {
    G.accentTone?.let { if (tint == gProminent(it.accent)) return it.onAccent }
    val ground = G.ground
    val liquid = G.groundTone.liquid
    return remember(ground, liquid, tint) { ground.inkOnTint(tint, liquid) }
}

/** The accent of a chosen control: its darker step where white only holds on that one. */
@Composable
internal fun gChosenAccent(): Color {
    val colors = G.colors
    if (G.accentTone != null) return colors.accent
    val ground = G.ground
    val liquid = G.groundTone.liquid
    return remember(ground, liquid, colors) { ground.chosenAccent(colors.accent, colors.accentText, liquid) }
}

@Composable
internal fun gHoldsOnGlass(text: Color): Boolean {
    val ground = G.ground
    val liquid = G.groundTone.liquid
    return remember(ground, liquid, text) { ground.worstContrast(text, Color.Transparent, liquid) >= GGlassValues.textMinimum }
}

internal fun GGroundSpec.inkOnTint(tint: Color, liquid: Float): Color =
    if (worstContrast(Color.White, tint, liquid) >= GGlassValues.textMinimum) Color.White
    else listOf(Color.White, GPalette.graphite1000).maxBy { worstContrast(it, tint, liquid) }

internal fun GGroundSpec.chosenAccent(accent: Color, darker: Color, liquid: Float): Color =
    listOf(accent, darker).firstOrNull { worstContrast(Color.White, gProminent(it), liquid) >= GGlassValues.textMinimum } ?: accent

internal fun GGroundSpec.worstContrast(text: Color, tint: Color, liquid: Float): Double =
    tintPoints(tint, liquid).minOf { GLuminance.contrast(GLuminance.rgb(it), GLuminance.rgb(text)) }

internal fun GGroundSpec.tintPoints(tint: Color, liquid: Float): List<Color> {
    val wash = light.color.copy(alpha = light.strength.coerceIn(0f, 1f))
    val grounds = stops.flatMap { listOf(it, wash.compositeOver(it)) }.map { it.brightened(GGlassValues.brightnessLiquid) }
    val glasses = grounds.map { Color.White.copy(alpha = liquid).compositeOver(it) } + glass.copy(alpha = GGlassValues.reduced).compositeOver(middle)
    val pressed = Color.White.copy(alpha = GGlassValues.controlPressLight)
    return glasses.flatMap { listOf(it, pressed.compositeOver(it)) }.map { tint.compositeOver(it) }
}

private fun Color.brightened(by: Float) =
    Color((red * by).coerceAtMost(1f), (green * by).coerceAtMost(1f), (blue * by).coerceAtMost(1f))
