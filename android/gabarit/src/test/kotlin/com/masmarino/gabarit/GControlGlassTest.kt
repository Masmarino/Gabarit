package com.masmarino.gabarit

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.compositeOver
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** Every contrast is taken at the worst point of the ground. */
class GControlGlassTest {
    @Test fun textOnTintedGlassHolds() {
        for (ground in GGrounds.all) {
            val colors = if (ground.mode == GGroundMode.LIGHT) GLightColors else GDarkColors
            val liquid = gToneOf(ground).liquid
            for ((name, color) in listOf("accent" to colors.accent, "primary" to colors.primary)) {
                val tint = gProminent(color)
                val text = ground.inkOnTint(tint, liquid)
                val worst = ground.tintPoints(tint, liquid).minOf { GLuminance.contrast(GLuminance.rgb(it), GLuminance.rgb(text)) }
                assertTrue("${ground.name} $name: $worst", worst >= GGlassValues.textMinimum)
            }
        }
    }

    @Test fun chosenControlsAreWhite() {
        for (ground in GGrounds.all.filter { it.accent == null }) {
            val colors = if (ground.mode == GGroundMode.LIGHT) GLightColors else GDarkColors
            val liquid = gToneOf(ground).liquid
            val tint = gProminent(ground.chosenAccent(colors.accent, liquid))
            assertEquals(ground.name, Color.White, ground.inkOnTint(tint, liquid))
        }
    }

    @Test fun accentHoldsOnItsGround() {
        val accented = GGrounds.all.filter { it.accent != null }
        assertTrue("no ambiance with an accent", accented.isNotEmpty())
        for (ground in accented) {
            val tone = gToneOf(ground)
            val accent = ground.accentTone()!!
            fun contrast(a: Color, b: Color) = GLuminance.contrast(GLuminance.rgb(a), GLuminance.rgb(b))
            val veiled = ground.worstPoints.map { GLuminance.byteColor(GLuminance.laid(GLuminance.rgb(ground.glass), tone.veil.toDouble(), it)) }
            val k = ground.kind.values
            val surfaces = veiled.flatMap { v -> listOf(v) + listOf(k.thin, k.regular, k.thick).map { ground.glass.copy(alpha = it).compositeOver(v) } }
            val fills = listOf(accent.accent) + veiled.map { gProminent(accent.accent).compositeOver(it) } +
                ground.tintPoints(gProminent(accent.accent), tone.liquid)
            val onAccent = fills.minOf { contrast(accent.onAccent, it) }
            val edge = veiled.minOf { contrast(accent.accent, it) }
            val text = surfaces.minOf { contrast(accent.accentText, it) }
            assertTrue("${ground.name} on the accent: $onAccent", onAccent >= GGlassValues.textMinimum)
            assertTrue("${ground.name} accent on the ground: $edge", edge >= GGlassValues.edgeMinimum)
            assertTrue("${ground.name} accent text: $text", text >= GGlassValues.textMinimum - 0.02)
        }
    }

    @Test fun aLensStandsOutOnALightPanel() {
        for (ground in GGrounds.all.filter { it.kind == GGlassKind.LIGHT }) {
            val tone = gToneOf(ground)
            val k = ground.kind.values
            val pages = ground.stops.flatMap { listOf(it, ground.light.color.copy(alpha = ground.light.strength.coerceIn(0f, 1f)).compositeOver(it)) }
                .map { ground.glass.copy(alpha = tone.veil).compositeOver(it) }
            val surfaces = pages.flatMap { page -> listOf(k.thin, k.regular, k.thick).map { ground.glass.copy(alpha = it).compositeOver(page) } } +
                ground.glass.copy(alpha = GGlassValues.reduced).compositeOver(ground.middle)
            fun contrast(a: Color, b: Color) = GLuminance.contrast(GLuminance.rgb(a), GLuminance.rgb(b))
            val lens = surfaces.minOf { surface ->
                val glass = Color.White.copy(alpha = tone.liquid * 0.6f).compositeOver(surface)
                contrast(tone.ink.copy(alpha = GNestedEdge.BOTTOM).compositeOver(glass), surface)
            }
            assertTrue("${ground.name}: $lens", lens >= 1.3)
        }
    }
}
