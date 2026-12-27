package com.masmarino.gabarit

import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/** A dot of colour: a state, a role, a list. `rim`: a ring of the colour behind it, taken inside `size`. */
@Composable
fun GDot(color: Color, modifier: Modifier = Modifier, size: Dp = 8.dp, rim: Color? = null, rimWidth: Dp = 2.dp) {
    Box(modifier.size(size).then(if (rim == null) Modifier else Modifier.background(rim, CircleShape).padding(rimWidth)).background(color, CircleShape))
}

/** A dot and a few words ("12 online"), read as one; the dot's colour changes softly. */
@Composable
fun GDotLabel(text: String, color: Color, modifier: Modifier = Modifier, style: TextStyle = G.type.footnote, ink: Color = G.colors.textDiscret) {
    val shown by animateColorAsState(color, tween(350), label = "dot")
    Row(modifier.semantics(mergeDescendants = true) {}, verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(5.dp)) {
        GDot(shown, size = 7.dp)
        Text(text, style = style, color = ink, maxLines = 1)
    }
}
