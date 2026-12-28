package com.masmarino.gabarit

import androidx.compose.runtime.Immutable
import androidx.compose.ui.graphics.Color
import kotlin.math.min

/** What a ground asks of what lies on it: its veil, its ink and its steps' opacities, its liquid glass's white, its shadows. */
@Immutable
data class GGroundTone(val veil: Float, val ink: Color, val ink2: Float, val ink3: Float, val liquid: Float, val shade: Color)

private const val ROUNDING = 1e-6
private val hundredths = (0..100).map { it / 100.0 }

/** A card is a veil the ground shows through: white on a light ground, ink on a dark one. */
private val GGroundSpec.cardVeil: Color get() = if (mode == GGroundMode.LIGHT) Color.White else resolvedInk

private val GGroundSpec.cardOpacity: Float
    get() {
        val tinted = kind == GGlassKind.TINTED
        return when {
            mode == GGroundMode.LIGHT -> if (tinted) GGlassValues.cardLightTinted else GGlassValues.cardLight
            stops.all { it.copy(alpha = 1f) == Color.Black } -> GGlassValues.cardBlack
            else -> if (tinted) GGlassValues.cardDarkTinted else GGlassValues.cardDark
        }
    }

internal val GGroundSpec.cardFill: Color get() = cardVeil.copy(alpha = cardOpacity)

/** From the opacity itself: a colour rounds its own to a byte. */
private fun GGroundSpec.onCard(under: DoubleArray): DoubleArray = GLuminance.laid(GLuminance.rgb(cardVeil), cardOpacity.toDouble(), under)

/** The least veil, then the least ink, then the most white that keep every text readable at the worst points; null if none does. */
internal fun GGroundSpec.tone(): GGroundTone? {
    val ink = GLuminance.rgb(resolvedInk)
    val glass = GLuminance.rgb(glass)
    val white = doubleArrayOf(1.0, 1.0, 1.0)
    val points = worstPoints
    fun holds(veil: Double, alpha: Double, minimum: Double, liquid: Double = 0.0) = points.all { point ->
        val under = GLuminance.laid(white, liquid, GLuminance.laid(glass, veil, point))
        GLuminance.contrast(GLuminance.laid(ink, alpha, under), under) >= minimum
    }
    fun holdsOnCard(veil: Double, alpha: Double, minimum: Double) = points.all { point ->
        val under = onCard(GLuminance.laid(glass, veil, point))
        GLuminance.contrast(GLuminance.laid(ink, alpha, under), under) >= minimum
    }
    val text = GGlassValues.textMinimum.toDouble()
    val edge = GGlassValues.edgeMinimum.toDouble()
    val veil = hundredths.firstOrNull {
        holds(it, 1.0, text) && holds(it, GGlassValues.inkSecondaryMax.toDouble(), text) &&
            holds(it, GGlassValues.inkDiscretMax.toDouble(), edge)
    } ?: return null
    val ink2 = hundredths.firstOrNull { it >= GGlassValues.inkSecondary - ROUNDING && holds(veil, it, text) && holdsOnCard(veil, it, text) } ?: 1.0
    val ink3 = hundredths.firstOrNull { it >= GGlassValues.inkDiscret - ROUNDING && holds(veil, it, edge) && holdsOnCard(veil, it, edge) } ?: 1.0
    val liquid = hundredths.lastOrNull { it <= kind.values.liquid + ROUNDING && holds(veil, 1.0, text, it) } ?: 0.0
    return GGroundTone(veil.toFloat(), resolvedInk, ink2.toFloat(), ink3.toFloat(), liquid.toFloat(), resolvedShade)
}

internal fun GGroundSpec.accentTone(): GAccentTone? = accent?.let { color -> tone()?.let { accentToneOn(it, color) } }

internal fun GGroundSpec.accentToneOn(tone: GGroundTone, color: Color): GAccentTone {
    val accent = GLuminance.rgb(color)
    val ink = GLuminance.rgb(tone.ink)
    val glass = GLuminance.rgb(glass)
    val densities = kind.values.let { listOf(it.thin, it.regular, it.thick) }
    val veiled = worstPoints.map { GLuminance.laid(glass, tone.veil.toDouble(), it) }
    val surfaces = veiled + veiled.flatMap { under -> densities.map { GLuminance.laid(glass, it.toDouble(), under) } + onCard(under) }
    val fills = listOf(accent) + veiled.map { GLuminance.laid(accent, GGlassValues.controlProminent.toDouble(), it) }
    val text = GAccentRule.amounts.asSequence().map { amount -> DoubleArray(3) { accent[it] + (ink[it] - accent[it]) * amount } }
        .firstOrNull { mix -> surfaces.all { GLuminance.contrast(mix, it) >= GGlassValues.textMinimum - 1e-9 } } ?: ink
    val onAccent = GAccentRule.inks.maxBy { candidate -> fills.minOf { GLuminance.contrast(GLuminance.rgb(candidate), it) } }
    val selected = if (mode == GGroundMode.LIGHT) GAccentRule.SELECTED_LIGHT else GAccentRule.SELECTED_DARK
    return GAccentTone(color, GLuminance.byteColor(text), onAccent, selected)
}

private object GAccentRule {
    private const val STEP = 0.05
    const val SELECTED_LIGHT = 0.1f
    const val SELECTED_DARK = 0.16f
    val inks = listOf(Color.White, GPalette.slate900)
    val amounts = (0..Math.round(1 / STEP).toInt()).map { min(it * STEP, 1.0) }
}

internal fun gToneOf(spec: GGroundSpec): GGroundTone = GToneCache.of(spec)

private object GToneCache {
    private const val KEPT = 48
    private val tones = object : LinkedHashMap<GGroundSpec, GGroundTone>(16, 0.75f, true) {
        override fun removeEldestEntry(eldest: MutableMap.MutableEntry<GGroundSpec, GGroundTone>?) = size > KEPT
    }

    @Synchronized
    fun of(spec: GGroundSpec): GGroundTone = tones.getOrPut(spec) {
        spec.tone() ?: GGroundTone(GGlassValues.reduced, spec.resolvedInk, 1f, 1f, 0f, spec.resolvedShade)
    }
}
