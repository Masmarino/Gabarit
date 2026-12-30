package com.masmarino.gabarit

import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color

/** What a weather symbol looks like from afar, by its name on Apple platforms (`cloud.rain.fill`), on an opaque ground that ink stays readable on. */
enum class GWeatherTone(internal val light: Color, internal val dark: Color) {
    Sun(Color(0xFFFFF1CC), Color(0xFF3A3120)),
    Cloud(Color(0xFFE1E6EE), Color(0xFF2F343D)),
    Rain(Color(0xFFD3E6FB), Color(0xFF1F3550)),
    Night(Color(0xFFE1E0F8), Color(0xFF2B2A4A));

    val ground: Color @Composable get() = ground(G.isDark)

    /** For what Compose does not draw. */
    fun ground(dark: Boolean): Color = if (dark) this.dark else light

    companion object {
        fun of(symbol: String) = when {
            listOf("rain", "drizzle", "snow", "bolt").any { it in symbol } -> Rain
            "moon" in symbol -> Night
            "sun" in symbol -> Sun
            else -> Cloud
        }
    }
}

/** A chance of rain, written on a card. */
internal val rainText: Color @Composable get() = gRainText(G.isDark)

fun gRainText(dark: Boolean): Color = if (dark) Color(0xFF8CC4FF) else Color(0xFF14559A)
