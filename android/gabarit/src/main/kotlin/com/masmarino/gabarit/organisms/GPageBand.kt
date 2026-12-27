package com.masmarino.gabarit

import androidx.compose.foundation.border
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
import androidx.compose.ui.input.key.type
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp

/** The band under a page's bar: its icon, its title, the sentence that says what it is for; `accessory`: on the right. */
@Composable
fun GPageBand(icon: String, title: String, summary: String, accessory: @Composable () -> Unit = {}) {
    val colors = G.colors
    val inSheet = LocalGInSheet.current
    val ink = if (inSheet) colors.textPrimary else colors.ink
    val quiet = if (inSheet) colors.textDiscret else colors.ink2
    val tile = RoundedCornerShape(GRadius.row)
    Row(Modifier.fillMaxWidth().padding(start = 20.dp, end = 20.dp, top = 6.dp, bottom = 18.dp),
        verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(14.dp)) {
        Box(Modifier.size(48.dp).then(if (inSheet) Modifier.border(1.dp, colors.hairline, tile) else Modifier.gGlass(GGlassDensity.Thin, tile)),
            contentAlignment = Alignment.Center) {
            GIcon(icon, size = 22f, color = ink)
        }
        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(3.dp)) {
            Text(title, style = G.type.title2, color = ink, modifier = Modifier.semantics { heading() })
            Text(summary, style = G.type.subheadline, color = quiet)
        }
        accessory()
    }
}
