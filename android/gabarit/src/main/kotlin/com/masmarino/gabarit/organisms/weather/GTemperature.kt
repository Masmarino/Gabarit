package com.masmarino.gabarit

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.lerp

// On a light ground, then on a dark one: the light ones are darker, to stand out from the page.
private val Temperatures = listOf(
    Triple(-10f, Color(0xFF7466E8), Color(0xFF9A8CFF)), Triple(0f, Color(0xFF3F8FE8), Color(0xFF5AAEFF)),
    Triple(8f, Color(0xFF22A7D6), Color(0xFF4CC9F0)), Triple(14f, Color(0xFF2FAF6A), Color(0xFF5FD68B)),
    Triple(20f, Color(0xFFE0A800), Color(0xFFF6D34A)), Triple(27f, Color(0xFFF07F1A), Color(0xFFFF9F38)),
    Triple(35f, Color(0xFFE5423A), Color(0xFFFF5A4F)),
)

/** The colour of a temperature in degrees Celsius, always the same: a warm day looks warm next to any other. */
fun gTemperatureColor(celsius: Float, dark: Boolean): Color {
    fun color(at: Int) = Temperatures[at].let { if (dark) it.third else it.second }
    val above = Temperatures.indexOfFirst { it.first > celsius }
    if (above == 0) return color(0)
    if (above < 0) return color(Temperatures.lastIndex)
    val (from, to) = Temperatures[above - 1].first to Temperatures[above].first
    return lerp(color(above - 1), color(above), (celsius - from) / (to - from))
}
