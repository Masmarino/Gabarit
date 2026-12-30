package com.masmarino.gabarit

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class GWeatherToneTest {
    @Test fun rainShowsFromAfar() {
        val tones = listOf("sun.max.fill", "cloud.sun.fill", "cloud.fill", "cloud.fog.fill", "cloud.moon.fill", "cloud.bolt.rain.fill", "cloud.snow.fill")
        with(GWeatherTone) { assertEquals(listOf(GWeatherTone.Sun, GWeatherTone.Sun, GWeatherTone.Cloud, GWeatherTone.Cloud, GWeatherTone.Night, GWeatherTone.Rain, GWeatherTone.Rain), tones.map(::of)) }
    }

    @Test fun inkReadsOnEveryGround() = GWeatherTone.entries.forEach { tone ->
        fun contrast(a: androidx.compose.ui.graphics.Color, b: androidx.compose.ui.graphics.Color) = GLuminance.contrast(GLuminance.rgb(a), GLuminance.rgb(b))
        assertTrue("$tone, light", contrast(GLightColors.textPrimary, tone.light) >= 7)
        assertTrue("$tone, dark", contrast(GDarkColors.textPrimary, tone.dark) >= 7)
    }
}
