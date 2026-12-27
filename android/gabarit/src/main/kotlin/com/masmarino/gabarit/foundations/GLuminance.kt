package com.masmarino.gabarit

import androidx.compose.ui.graphics.Color
import kotlin.math.max
import kotlin.math.min
import kotlin.math.pow
import kotlin.math.roundToInt

/** WCAG's luminance and contrast, in doubles as the token generator computes them. */
internal object GLuminance {
    fun rgb(color: Color) = doubleArrayOf(color.red.toDouble(), color.green.toDouble(), color.blue.toDouble())

    fun of(color: Color) = of(rgb(color))

    fun of(c: DoubleArray): Double {
        fun channel(v: Double) = if (v <= 0.04045) v / 12.92 else ((v + 0.055) / 1.055).pow(2.4)
        return 0.2126 * channel(c[0]) + 0.7152 * channel(c[1]) + 0.0722 * channel(c[2])
    }

    fun contrast(a: DoubleArray, b: DoubleArray): Double {
        val la = of(a)
        val lb = of(b)
        return (max(la, lb) + 0.05) / (min(la, lb) + 0.05)
    }

    fun laid(top: DoubleArray, opacity: Double, under: DoubleArray) =
        DoubleArray(3) { top[it] * opacity + under[it] * (1 - opacity) }

    fun byteColor(c: DoubleArray) = Color(roundHalfEven(c[0] * 255), roundHalfEven(c[1] * 255), roundHalfEven(c[2] * 255))

    fun roundHalfEven(value: Double): Int = Math.rint(value).roundToInt()
}
