package com.masmarino.gabarit

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.unit.dp

/** A colour set by hand: its hue, its saturation, its brightness, each a slider. The three names under `title` come from the app. */
@Composable
fun GColorMixer(title: String, color: Color, hueTitle: String, saturationTitle: String, brightnessTitle: String, modifier: Modifier = Modifier,
                onChange: (Color) -> Unit) {
    val colors = G.colors
    val hsv = remember(color) { FloatArray(3).also { android.graphics.Color.colorToHSV(color.toArgb(), it) } }
    // Read afresh at every move of a slider (the colour changes while one drags).
    val current by rememberUpdatedState(hsv)
    val change by rememberUpdatedState(onChange)
    fun write(h: Float = current[0], s: Float = current[1], v: Float = current[2]) = change(Color(android.graphics.Color.HSVToColor(floatArrayOf(h, s, v))))
    Column(modifier.padding(horizontal = 16.dp, vertical = 8.dp), verticalArrangement = Arrangement.spacedBy(2.dp)) {
        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
            Box(Modifier.size(22.dp).background(color, CircleShape).border(1.dp, colors.hairline, CircleShape))
            Text(title, style = G.type.body, color = colors.textPrimary)
        }
        Text(hueTitle, style = G.type.caption, color = colors.textDiscret)
        GSlider(hsv[0], { write(h = it) }, range = 0f..359f)
        Text(saturationTitle, style = G.type.caption, color = colors.textDiscret)
        GSlider(hsv[1], { write(s = it) })
        Text(brightnessTitle, style = G.type.caption, color = colors.textDiscret)
        GSlider(hsv[2], { write(v = it) })
    }
}
