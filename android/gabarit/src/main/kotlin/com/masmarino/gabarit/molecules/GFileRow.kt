package com.masmarino.gabarit

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/** A file; a ring while it is on its way (`sending`, 0 to 1). */
@Composable
fun GFileRow(name: String, detail: String, icon: String, modifier: Modifier = Modifier, ink: Color = G.colors.textPrimary, detailInk: Color = ink.copy(alpha = 0.75f),
             iconGround: Color = G.colors.accent.copy(alpha = 0.14f), iconTint: Color = ink, iconGroundSize: Dp = 42.dp, iconRadius: Dp = 10.dp, iconSize: Dp = 24.dp,
             nameStyle: TextStyle = G.type.callout.copy(fontWeight = FontWeight.SemiBold), detailStyle: TextStyle = G.type.caption2, nameLines: Int = 2,
             detailLines: Int = Int.MAX_VALUE, gap: Dp = 12.dp, sending: Float? = null, ringSize: Dp = 26.dp) {
    Row(modifier.padding(horizontal = 12.dp, vertical = 10.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(gap)) {
        Box(Modifier.size(iconGroundSize).background(iconGround, RoundedCornerShape(iconRadius)), contentAlignment = Alignment.Center) {
            if (sending != null) GSpinner(size = ringSize, color = ink, progress = sending)
            else GIcon(icon, null, tint = iconTint, modifier = Modifier.size(iconSize))
        }
        Column(Modifier.weight(1f)) {
            Text(name, style = nameStyle, color = ink, maxLines = nameLines, overflow = TextOverflow.MiddleEllipsis)
            Text(detail, style = detailStyle, color = detailInk, maxLines = detailLines)
        }
    }
}

/** An attached file in a text, on a trace of the ink: its icon, its name, a word on it; `trailing`: what opens it. */
@Composable
fun GAttachmentRow(name: String, detail: String, icon: String, onClick: () -> Unit, modifier: Modifier = Modifier, enabled: Boolean = true, trailing: String? = null) {
    val colors = G.colors
    Row(
        modifier.fillMaxWidth().clip(RoundedCornerShape(12.dp)).background(colors.ink.copy(alpha = 0.05f))
            .clickable(enabled = enabled, role = Role.Button, onClick = onClick).padding(horizontal = 12.dp, vertical = 10.dp),
        verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        GIcon(icon, null, tint = colors.accent, modifier = Modifier.size(20.dp))
        Column(Modifier.weight(1f)) {
            Text(name, style = G.type.callout, color = colors.textPrimary, maxLines = 1, overflow = TextOverflow.Ellipsis)
            Text(detail, style = G.type.caption, color = colors.textSecondary)
        }
        if (trailing != null) GIcon(trailing, null, tint = colors.textSecondary, modifier = Modifier.size(16.dp))
    }
}
