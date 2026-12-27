package com.masmarino.gabarit

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp

/** Whose settings these are: their `photo`, lifted, their name, a line under it; a touch opens the profile. */
@Composable
fun GProfileHeader(name: String, detail: String?, onClick: () -> Unit, modifier: Modifier = Modifier, photo: @Composable () -> Unit) {
    Column(modifier.fillMaxWidth().clickable(role = Role.Button, onClick = onClick).padding(vertical = 6.dp),
        horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(12.dp)) {
        // An opaque ground under the photo: its shadow is not seen through a translucent one.
        Box(Modifier.shadow(14.dp, CircleShape).background(G.surfaceOpaque, CircleShape)) { photo() }
        Column(horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(2.dp)) {
            Text(name, style = G.type.title2.copy(fontWeight = FontWeight.SemiBold), color = G.colors.textPrimary)
            if (detail != null) Text(detail, style = G.type.caption, color = G.colors.textSecondary)
        }
    }
}
