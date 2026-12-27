package com.masmarino.gabarit

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/** An icon in its tint on a trace of it (`wash`), or on a `ground` of its own. */
@Composable
fun GSymbolDisc(icon: String, size: Dp, modifier: Modifier = Modifier, tint: Color = G.colors.accent, iconSize: Dp = 24.dp, wash: Float = 0.12f,
                shape: Shape = CircleShape, iconTint: Color = tint, ground: Color = tint.copy(alpha = wash), description: String? = null) {
    Box(modifier.size(size).background(ground, shape), contentAlignment = Alignment.Center) {
        GIcon(icon, description, tint = iconTint, modifier = Modifier.size(iconSize))
    }
}

/** The same disc, a number or a letter in place of the icon (a step, a rule). */
@Composable
fun GNumberDisc(text: String, size: Dp = 22.dp, modifier: Modifier = Modifier, tint: Color = G.colors.accent, wash: Float = 0.12f,
                style: TextStyle = G.type.caption.copy(fontWeight = FontWeight.Bold), ground: Color = tint.copy(alpha = wash)) {
    Box(modifier.size(size).background(ground, CircleShape), contentAlignment = Alignment.Center) {
        Text(text, style = style, color = tint)
    }
}

/** An icon in two discs of its tint, one in the other: an empty page's. */
@Composable
internal fun GSymbolHalo(icon: String, tint: Color, modifier: Modifier = Modifier) {
    Box(modifier.size(84.dp).background(tint.copy(alpha = 0.08f), CircleShape), contentAlignment = Alignment.Center) {
        GSymbolDisc(icon, 60.dp, tint = tint, iconSize = 26.dp, wash = 0.14f)
    }
}
