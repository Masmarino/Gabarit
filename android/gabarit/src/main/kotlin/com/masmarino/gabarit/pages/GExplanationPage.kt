package com.masmarino.gabarit

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp

/** The whole screen explains what is missing, and what can be done: an icon, a title, a sentence, buttons. */
@Composable
fun GExplanationPage(icon: String, title: String, message: String, modifier: Modifier = Modifier, actions: @Composable ColumnScope.() -> Unit = {}) {
    val colors = G.colors
    Column(modifier.fillMaxSize().gPageGround().statusBarsPadding().navigationBarsPadding().padding(horizontal = 24.dp, vertical = 72.dp),
        horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(14.dp, Alignment.CenterVertically)) {
        GIcon(icon, null, tint = colors.textSecondary, modifier = Modifier.size(44.dp))
        Text(title, style = G.type.title2, color = colors.textPrimary, textAlign = TextAlign.Center)
        Text(message, style = G.type.callout, color = colors.textSecondary, textAlign = TextAlign.Center)
        Column(Modifier.padding(top = 8.dp), verticalArrangement = Arrangement.spacedBy(10.dp), content = actions)
    }
}
