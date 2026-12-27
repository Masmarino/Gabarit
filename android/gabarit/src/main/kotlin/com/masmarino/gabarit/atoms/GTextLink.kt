package com.masmarino.gabarit

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp

/** A few words to touch. `shape`: what the press's veil keeps to; `role`: a tab's or a radio button's, when one of several. */
@Composable
fun GTextLink(title: String, onClick: () -> Unit, modifier: Modifier = Modifier, style: TextStyle = G.type.caption.copy(fontWeight = FontWeight.SemiBold),
              color: Color = G.colors.accentText, shape: Shape? = RoundedCornerShape(GRadius.sm), padding: PaddingValues = PaddingValues(6.dp),
              enabled: Boolean = true, textAlign: TextAlign? = null, clickLabel: String? = null, ground: Color = Color.Transparent,
              maxLines: Int = Int.MAX_VALUE, overflow: TextOverflow = TextOverflow.Clip, role: Role = Role.Button) {
    Text(title, style = style, color = color, textAlign = textAlign, maxLines = maxLines, overflow = overflow, modifier = modifier.then(if (shape == null) Modifier else Modifier.clip(shape))
        .background(ground).clickable(enabled = enabled, onClickLabel = clickLabel, role = role, onClick = onClick).padding(padding))
}
