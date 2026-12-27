package com.masmarino.gabarit

import androidx.compose.runtime.Immutable
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.lerp
import kotlin.math.abs
import kotlin.math.cos
import kotlin.math.max
import kotlin.math.min
import kotlin.math.sin

/** Whether a ground takes dark ink (LIGHT) or light ink (DARK). */
enum class GGroundMode { LIGHT, DARK }

/** A radial wash of [color] at ([x], [y]), fractions of the window; [radius] is a fraction of its longer side. */
@Immutable
data class GGroundLight(val color: Color, val x: Float, val y: Float, val radius: Float, val strength: Float)

/** A gradient of 1 to 4 [stops] at [angle] (CSS degrees) and its [light]; [glass] colours its glass and its veil. */
@Immutable
data class GGroundSpec(
    val name: String,
    val mode: GGroundMode,
    val kind: GGlassKind,
    val angle: Float,
    val stops: List<Color>,
    val light: GGroundLight,
    val glass: Color,
    val ink: Color? = null,
    val shade: Color? = null,
    val accent: Color? = null,
) {
    init { require(stops.size in 1..4) { "a ground has 1 to 4 stops" } }

    internal val isAmbience: Boolean get() = name == AMBIENCE

    internal val corners: List<Color>?
        get() = when {
            !isAmbience || stops.size < 3 -> null
            stops.size == 3 -> stops + channelMix(stops[2], stops[1], FOURTH_CORNER_MIX)
            else -> stops
        }

    internal val resolvedInk: Color
        get() = ink ?: if (mode == GGroundMode.LIGHT) GLightColors.textPrimary else GDarkColors.textPrimary

    internal val resolvedShade: Color
        get() = shade ?: deepened(stops.minBy { GLuminance.of(it) })

    private val lightStop: Int
        get() {
            val radians = Math.toRadians(angle.toDouble())
            val dx = sin(radians)
            val dy = -cos(radians)
            val reach = (abs(dx) + abs(dy)) / 2
            val along = min(max(((light.x - 0.5) * dx + (light.y - 0.5) * dy) / reach / 2 + 0.5, 0.0), 1.0)
            return GLuminance.roundHalfEven(along * (stops.size - 1))
        }

    internal val worstPoints: List<DoubleArray>
        get() = stops.map { GLuminance.rgb(it) } +
            listOf(GLuminance.laid(GLuminance.rgb(light.color), light.strength.toDouble(), GLuminance.rgb(stops[lightStop])))

    companion object {
        private const val AMBIENCE = "ambience"
        private const val FOURTH_CORNER_MIX = 0.35f
        private val ambienceDarkGlass = Color(0xFF161C24)

        /** The ground of 1 to 4 colours the user chose, the first also its light; null without a colour. */
        fun ambience(colors: List<Color>, dark: Boolean): GGroundSpec? {
            val stops = colors.take(4).map { it.copy(alpha = 1f) }.ifEmpty { return null }
            return GGroundSpec(
                name = AMBIENCE,
                mode = if (dark) GGroundMode.DARK else GGroundMode.LIGHT,
                kind = GGlassKind.TINTED,
                angle = 135f,
                stops = stops,
                light = GGroundLight(stops.first(), 0.12f, 0.04f, 0.6f, 0.4f),
                glass = if (dark) ambienceDarkGlass else Color.White,
            )
        }

        /** One colour, as a ground. */
        fun plain(color: Color, mode: GGroundMode, kind: GGlassKind, glass: Color) =
            GGroundSpec("plain", mode, kind, 180f, listOf(color, color), GGroundLight(color, 0.5f, 0f, 1f, 0f), glass)

        private fun channelMix(from: Color, to: Color, share: Float): Color {
            fun at(x: Float, y: Float) = x + (y - x) * share
            return Color(at(from.red, to.red), at(from.green, to.green), at(from.blue, to.blue))
        }

        /** 70 % of the way to black, from each channel's byte: a Float channel is not exactly byte / 255. */
        private fun deepened(color: Color): Color {
            fun byte(channel: Float) = GLuminance.roundHalfEven(Math.rint(channel * 255.0) * 0.3) / 255f
            return Color(byte(color.red), byte(color.green), byte(color.blue))
        }
    }
}

internal val GGroundSpec.middle: Color
    get() = when {
        isAmbience -> Color(meanOf { it.red }, meanOf { it.green }, meanOf { it.blue })
        stops.size % 2 == 1 -> stops[stops.size / 2]
        else -> lerp(stops[stops.size / 2 - 1], stops[stops.size / 2], 0.5f)
    }

private fun GGroundSpec.meanOf(channel: (Color) -> Float): Float = stops.sumOf { channel(it).toDouble() }.toFloat() / stops.size
