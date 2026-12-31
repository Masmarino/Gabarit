package com.masmarino.gabarit

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/**
 * The sky of a weather symbol, by its name on Apple platforms (`cloud.rain.fill`): one colour each, the same everywhere.
 * `band`: a segment of a ribbon. `wash`: the top of a page, that ink stays readable on. Light, then dark.
 */
enum class GSky(internal val band: Pair<Color, Color>, internal val wash: Pair<Color, Color>) {
    Sun(Color(0xFFF8BB3D) to Color(0xFFE0A22C), Color(0xFFFFD98A) to Color(0xFF5A4212)),
    Bright(Color(0xFFF4D382) to Color(0xFFA98A3C), Color(0xFFFBE6B4) to Color(0xFF453A20)),
    Cloud(Color(0xFFB7C3D3) to Color(0xFF5A6578), Color(0xFFC3D0E2) to Color(0xFF2C3646)),
    Fog(Color(0xFFCBD1DA) to Color(0xFF6A717E), Color(0xFFC3D0E2) to Color(0xFF2C3646)),
    Rain(Color(0xFF5D9FE6) to Color(0xFF4A8BD4), Color(0xFF9FC4EE) to Color(0xFF173A63)),
    Snow(Color(0xFFA5D2F5) to Color(0xFF7FB4DE), Color(0xFFC4E1F8) to Color(0xFF24405A)),
    Storm(Color(0xFF7A6FD0) to Color(0xFF6F63C4), Color(0xFFC6C0EC) to Color(0xFF322B5C)),
    Night(Color(0xFF8088CC) to Color(0xFF4D5390), Color(0xFFCBCDF0) to Color(0xFF272A54));

    val color: Color @Composable get() = if (G.isDark) band.second else band.first

    companion object {
        fun of(symbol: String) = when {
            "bolt" in symbol -> Storm
            "snow" in symbol -> Snow
            "rain" in symbol || "drizzle" in symbol -> Rain
            "fog" in symbol -> Fog
            "moon" in symbol -> Night
            "cloud.sun" in symbol -> Bright
            "sun" in symbol -> Sun
            else -> Cloud
        }
    }
}

/** The sky hour after hour, or part after part: a segment for each symbol. */
@Composable
fun GSkyRibbon(symbols: List<String>, height: Dp, modifier: Modifier = Modifier) {
    Row(modifier.fillMaxWidth().height(height).clip(CircleShape), Arrangement.spacedBy(2.dp)) {
        for (symbol in symbols) Box(Modifier.weight(1f).fillMaxHeight().background(GSky.of(symbol).color))
    }
}

/** The sky at the top of a page, fading into its ground. Laid behind the page, up to the edge of the screen. */
@Composable
fun GSkyGround(symbol: String, modifier: Modifier = Modifier) {
    val wash = GSky.of(symbol).wash.let { if (G.isDark) it.second else it.first }
    Box(modifier.fillMaxWidth().height(420.dp).background(Brush.verticalGradient(listOf(wash, wash.copy(alpha = 0f)))))
}
