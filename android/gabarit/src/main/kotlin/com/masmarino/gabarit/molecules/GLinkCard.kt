package com.masmarino.gabarit

import androidx.compose.foundation.Image
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/** A link's preview, on glass: the page's picture, its title, a few words of it and its site; a touch opens it. */
@Composable
fun GLinkCard(title: String, description: String, site: String, modifier: Modifier = Modifier, image: ImageBitmap? = null, width: Dp = 260.dp, onClick: () -> Unit) {
    val colors = G.colors
    Column(modifier.width(width).gGlassCard(RoundedCornerShape(12.dp)).clickable(role = Role.Button, onClick = onClick)) {
        if (image != null) Image(image, null, contentScale = ContentScale.Crop, modifier = Modifier.fillMaxWidth().aspectRatio(260f / 136f))
        Column(Modifier.padding(horizontal = 12.dp, vertical = 9.dp), verticalArrangement = Arrangement.spacedBy(3.dp)) {
            Text(title, style = G.type.subheadline.copy(fontWeight = FontWeight.SemiBold), color = colors.textPrimary, maxLines = 2, overflow = TextOverflow.Ellipsis)
            if (description.isNotEmpty()) Text(description, style = G.type.caption, color = colors.textSecondary, maxLines = 2, overflow = TextOverflow.Ellipsis)
            Text(site, style = G.type.caption2, color = colors.textDiscret, maxLines = 1)
        }
    }
}
