package com.masmarino.gabarit

import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.LocalTextStyle
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

/** A person's or a place's own colour, lit from the top: behind an initial. */
fun gOwnColorBrush(color: Color): Brush = Brush.verticalGradient(listOf(color.copy(alpha = 0.95f), color.copy(alpha = 0.65f)))

/** Someone's picture or, without one, their initial on their own colour. `letterStyle`: the initial's family. */
@Composable
fun GAvatar(initial: String, color: Color, size: Dp, modifier: Modifier = Modifier, image: ImageBitmap? = null, description: String? = null,
            letterStyle: TextStyle = LocalTextStyle.current) {
    Box(
        modifier.size(size).clip(CircleShape).then(if (image == null) Modifier.background(gOwnColorBrush(color)) else Modifier)
            .border((size.value / 18).coerceAtLeast(1f).dp, Color.White.copy(alpha = 0.85f), CircleShape)
            .then(if (description == null) Modifier else Modifier.semantics { contentDescription = description }),
        contentAlignment = Alignment.Center,
    ) {
        if (image != null) Image(image, null, contentScale = ContentScale.Crop, modifier = Modifier.fillMaxSize())
        else Text(initial, style = letterStyle.copy(fontSize = (size.value * 0.45f).sp, fontWeight = FontWeight.SemiBold, color = Color.White))
    }
}

/** A picture in a disc, without a rim; without one, `placeholder` fills the disc (`GPersonPlaceholder`, `GInitialsPlaceholder`). */
@Composable
fun GPhotoDisc(image: ImageBitmap?, size: Dp, modifier: Modifier = Modifier, placeholder: @Composable BoxScope.() -> Unit) {
    if (image != null) Image(image, null, contentScale = ContentScale.Crop, modifier = modifier.size(size).clip(CircleShape))
    else Box(modifier.size(size).clip(CircleShape), contentAlignment = Alignment.Center, content = placeholder)
}

/** Nobody known yet: a silhouette on the track's grey. */
@Composable
fun BoxScope.GPersonPlaceholder(iconSize: Dp = 24.dp) {
    Box(Modifier.matchParentSize().background(G.colors.track, CircleShape), contentAlignment = Alignment.Center) {
        GIcon("person", null, tint = G.colors.textSecondary, modifier = Modifier.size(iconSize))
    }
}

/** Initials on a disc lit from its middle; `size`: the disc's. Hidden from screen readers (the name is beside). */
@Composable
fun BoxScope.GInitialsPlaceholder(initials: String, size: Dp, tint: Color = GPalette.graphite500) {
    Box(Modifier.matchParentSize().background(Brush.radialGradient(listOf(lerp(tint, Color.White, 0.45f), lerp(tint, Color.Black, 0.3f)),
        center = Offset.Unspecified)), contentAlignment = Alignment.Center) {
        Text(initials, color = Color.White, style = G.type.body.copy(fontWeight = FontWeight.SemiBold, fontSize = (size.value * 0.3f).sp),
            modifier = Modifier.clearAndSetSemantics { })
    }
}

/** Up to two avatars of `size`, the second laid on the first, below and to the right (a group). */
@Composable
fun GAvatarPair(count: Int, size: Dp, modifier: Modifier = Modifier, avatar: @Composable (index: Int) -> Unit) {
    val step = size * 0.4f
    Box(modifier.size(size + step)) {
        repeat(minOf(count, 2)) { index -> Box(Modifier.offset(x = step * index, y = step * index)) { avatar(index) } }
    }
}
