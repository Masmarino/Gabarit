package com.masmarino.gabarit

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/** A count of unread things: a pill of `color`, "99+" beyond 99. */
@Composable
fun GUnreadBadge(count: Int, modifier: Modifier = Modifier, color: Color = G.colors.error, ink: Color = Color.White, minSize: Dp = 18.dp,
                 style: TextStyle = G.type.caption2.copy(fontWeight = FontWeight.Bold), inset: Dp = 5.dp) {
    Box(modifier.heightIn(min = minSize).widthIn(min = minSize).background(color, RoundedCornerShape(50)).padding(horizontal = inset),
        contentAlignment = Alignment.Center) {
        Text(gBadgeText(count), color = ink, style = style, maxLines = 1)
    }
}

/** "@" on the accent: you are mentioned. `description`: what screen readers say (null: hidden from them). */
@Composable
fun GMentionBadge(modifier: Modifier = Modifier, size: Dp = 22.dp, description: String? = null, iconShare: Float = 0.64f) {
    Box(modifier.size(size).background(G.colors.accent, CircleShape)
        .then(if (description == null) Modifier else Modifier.semantics { contentDescription = description }), contentAlignment = Alignment.Center) {
        GIcon("at", null, tint = G.onAccent, modifier = Modifier.size(size * iconShare))
    }
}
