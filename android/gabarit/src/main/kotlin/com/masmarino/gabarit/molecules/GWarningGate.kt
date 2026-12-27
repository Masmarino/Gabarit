package com.masmarino.gabarit

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp

/** A warning before what is under it can be seen: a veil of the ground, a thick glass in its middle, the answers. */
@Composable
fun GWarningGate(icon: String, title: String, message: String, modifier: Modifier = Modifier, tint: Color = G.colors.error,
                 answers: @Composable ColumnScope.() -> Unit) {
    val colors = G.colors
    Box(modifier.fillMaxSize().background(G.backgroundOpaque.copy(alpha = 0.72f)).clickable(enabled = false) {}, contentAlignment = Alignment.Center) {
        Column(Modifier.padding(24.dp).widthIn(max = 380.dp).fillMaxWidth().gGlass(GGlassDensity.Thick, RoundedCornerShape(22.dp)).padding(22.dp),
            horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(12.dp)) {
            GSymbolDisc(icon, 64.dp, tint = tint, iconSize = 30.dp)
            Text(title, style = G.type.title3, color = colors.textPrimary, textAlign = TextAlign.Center)
            Text(message, style = G.type.callout, color = colors.textSecondary, textAlign = TextAlign.Center)
            Spacer(Modifier.height(4.dp))
            answers()
        }
    }
}
