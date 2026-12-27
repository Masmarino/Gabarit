package com.masmarino.gabarit

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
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

/** A small plain label on a ground of the caller's ("GIF", "BOT", "1 year"); `rim`: a fine line around it. */
@Composable
fun GTag(label: String, ground: Color, ink: Color, modifier: Modifier = Modifier, icon: String? = null, rim: Color? = null, shape: Shape = CircleShape,
         style: TextStyle = G.type.caption.copy(fontWeight = FontWeight.SemiBold), iconSize: Dp = 13.dp,
         padding: PaddingValues = PaddingValues(horizontal = 9.dp, vertical = 4.dp)) {
    Row(modifier.background(ground, shape).then(if (rim == null) Modifier else Modifier.border(1.dp, rim, shape)).padding(padding),
        verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(5.dp)) {
        if (icon != null) GIcon(icon, null, tint = ink, modifier = Modifier.size(iconSize))
        Text(label, style = style, color = ink, maxLines = 1)
    }
}

/** A dot of colour and a name in a capsule (a role, a list); `small`: among other text. */
@Composable
fun GDotChip(title: String, color: Color, modifier: Modifier = Modifier, ground: Color = G.colors.hover, small: Boolean = false) {
    Row(modifier.background(ground, CircleShape).border(1.dp, G.colors.hairline, CircleShape)
        .padding(horizontal = if (small) 8.dp else 9.dp, vertical = if (small) 3.dp else 5.dp),
        verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(if (small) 5.dp else 6.dp)) {
        GDot(color, size = if (small) 8.dp else 10.dp)
        Text(title, style = G.type.caption.copy(fontWeight = FontWeight.Medium), color = G.colors.textPrimary, maxLines = if (small) 1 else Int.MAX_VALUE)
    }
}
