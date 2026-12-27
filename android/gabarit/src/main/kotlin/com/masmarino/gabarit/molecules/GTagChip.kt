package com.masmarino.gabarit

import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

/** A tiny capsule beside a name: an image or a dot of colour, a few letters; a touch says more. `description`: said in place of the letters. */
@Composable
fun GTagChip(letters: String, description: String, clickLabel: String, onClick: () -> Unit, height: Dp, iconSize: Dp, fontSize: TextUnit,
             modifier: Modifier = Modifier, image: ImageBitmap? = null, dot: Color = G.colors.accent) {
    val colors = G.colors
    val shape = RoundedCornerShape(4.dp)
    val dark = colors.background.luminance() < 0.5f
    Row(modifier.height(height).clip(shape).background(colors.textPrimary.copy(alpha = if (dark) 0.12f else 0.08f), shape)
        .semantics(mergeDescendants = true) { contentDescription = description; role = Role.Button }
        .clickable(role = Role.Button, onClickLabel = clickLabel, onClick = onClick).padding(horizontal = 4.dp),
        verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(3.dp)) {
        if (image != null) Image(image, null, contentScale = ContentScale.Crop, modifier = Modifier.size(iconSize).clip(RoundedCornerShape(2.dp)))
        else GDot(dot, size = 8.dp)
        Text(letters, style = G.type.caption2.copy(fontWeight = FontWeight.SemiBold, fontSize = fontSize, lineHeight = fontSize, letterSpacing = 0.3.sp),
            color = colors.textSecondary, maxLines = 1, modifier = Modifier.clearAndSetSemantics { })
    }
}

/** A word that was added to a list, a capsule whose cross removes it. */
@Composable
fun GRemovableChip(text: String, removeTitle: String, modifier: Modifier = Modifier, onRemove: () -> Unit) {
    Row(modifier.clip(CircleShape).background(G.colors.hover).padding(start = 12.dp, end = 4.dp, top = 4.dp, bottom = 4.dp),
        verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(2.dp)) {
        Text(text, style = G.type.callout, color = G.colors.textPrimary)
        GDiscButton("xmark", removeTitle, onRemove, inset = 4.dp, tint = G.colors.textDiscret)
    }
}
