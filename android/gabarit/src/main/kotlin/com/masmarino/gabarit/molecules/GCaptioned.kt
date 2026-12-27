package com.masmarino.gabarit

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/** A square to choose (`GSelectableSwatch`) and its name under it, stronger once chosen; `note`: a word under it (what it asks for). */
@Composable
fun GCaptioned(title: String, selected: Boolean, modifier: Modifier = Modifier, style: TextStyle = G.type.footnote, gap: Dp = 6.dp,
               maxLines: Int = Int.MAX_VALUE, note: String? = null, swatch: @Composable () -> Unit) {
    Column(modifier, horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(gap)) {
        swatch()
        Text(title, style = style.copy(fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Normal),
            color = if (selected) G.colors.textPrimary else G.colors.textSecondary, maxLines = maxLines, overflow = if (maxLines == 1) TextOverflow.Ellipsis else TextOverflow.Clip)
        if (note != null) Text(note, style = G.type.caption2.copy(fontWeight = FontWeight.SemiBold), color = G.colors.accentText, maxLines = 1)
    }
}
