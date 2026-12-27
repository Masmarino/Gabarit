package com.masmarino.gabarit

import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.sp

/** The square icon of a place, an app, a game; without its image, `placeholder` on `ground`. */
@Composable
fun GEntityIcon(image: ImageBitmap?, size: Dp, modifier: Modifier = Modifier, radius: Dp = GRadius.md, ground: Brush? = null,
                contentScale: ContentScale = ContentScale.Crop, placeholder: @Composable BoxScope.() -> Unit = {}) {
    Box(modifier.size(size).clip(RoundedCornerShape(radius)).then(if (image == null && ground != null) Modifier.background(ground) else Modifier),
        contentAlignment = Alignment.Center) {
        if (image != null) Image(image, null, contentScale = contentScale, modifier = Modifier.fillMaxSize())
        else placeholder()
    }
}

/** One or two white letters in place of an icon of `size`. */
@Composable
fun GInitials(initials: String, size: Dp) {
    Text(initials, color = Color.White, fontSize = (size.value * 0.36f).sp, fontWeight = FontWeight.SemiBold)
}
