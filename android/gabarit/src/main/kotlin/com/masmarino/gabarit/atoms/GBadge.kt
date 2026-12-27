package com.masmarino.gabarit

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp

@Composable
fun GBadge(title: String, icon: String? = null, tone: GTone? = null) {
    val shape = RoundedCornerShape(GRadius.pill)
    val color = if (tone == null) G.colors.ink2 else G.colors.ink
    val tint = tone?.base?.copy(alpha = 0.24f) ?: Color.Transparent
    Row(Modifier.gControlGlass(shape, false, tint, thin = true, grow = false).clip(shape).padding(horizontal = 9.dp, vertical = 2.dp),
        verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(4.dp)) {
        if (icon != null) GIcon(icon, size = 10f, color = color)
        Text(title, style = G.type.caption2.copy(fontWeight = FontWeight.SemiBold), color = color)
    }
}
