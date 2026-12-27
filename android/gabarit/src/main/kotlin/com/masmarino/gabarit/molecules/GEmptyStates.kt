package com.masmarino.gabarit

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp

/** An empty part of a page, drawn: the icon in two discs of its tint, a title, a sentence, what to do. */
@Composable
fun GEmptySection(icon: String, tint: Color, title: String, message: String, modifier: Modifier = Modifier, action: (@Composable () -> Unit)? = null) {
    val colors = G.colors
    Column(modifier.fillMaxWidth().padding(vertical = 22.dp, horizontal = 16.dp), horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(8.dp)) {
        GSymbolHalo(icon, tint)
        Text(title, style = G.type.headline, color = colors.textPrimary, textAlign = TextAlign.Center)
        Text(message, style = G.type.callout, color = colors.textDiscret, textAlign = TextAlign.Center)
        if (action != null) Box(Modifier.padding(top = 4.dp)) { action() }
    }
}

/** Nothing in a card yet: one quiet line, its icon before it. */
@Composable
fun GEmptyLine(text: String, icon: String? = null, modifier: Modifier = Modifier) {
    Row(modifier.padding(16.dp), horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
        if (icon != null) GIcon(icon, null, tint = G.colors.textDiscret, modifier = Modifier.size(18.dp))
        Text(text, style = G.type.callout, color = G.colors.textDiscret)
    }
}

/** A list with nothing in it: a quiet icon, a title and a sentence, in the middle of the page. */
@Composable
fun GEmptyList(icon: String, title: String, message: String, modifier: Modifier = Modifier) {
    Column(modifier.fillMaxSize().padding(32.dp), horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.Center) {
        GIcon(icon, null, tint = G.colors.textDiscret, modifier = Modifier.size(40.dp))
        Spacer(Modifier.height(12.dp))
        Text(title, style = G.type.headline, color = G.colors.textPrimary, textAlign = TextAlign.Center)
        Text(message, style = G.type.callout, color = G.colors.textSecondary, textAlign = TextAlign.Center)
    }
}

/** A pane where nothing is chosen yet: an icon and a few words. */
@Composable
fun GEmptyPane(icon: String, text: String, modifier: Modifier = Modifier) {
    Column(modifier.fillMaxSize(), horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(10.dp, Alignment.CenterVertically)) {
        GIcon(icon, null, tint = G.colors.textDiscret, modifier = Modifier.size(40.dp))
        Text(text, style = G.type.callout, color = G.colors.textSecondary)
    }
}

/** An empty page: an icon in a framed square, a title, a sentence, and what to do (a primary button). */
@Composable
fun GEmptyState(icon: String, title: String, message: String, modifier: Modifier = Modifier, actionTitle: String? = null,
                actionIcon: String? = null, action: (() -> Unit)? = null) {
    val colors = G.colors
    Column(modifier.fillMaxSize().padding(24.dp), verticalArrangement = Arrangement.spacedBy(24.dp, Alignment.CenterVertically),
        horizontalAlignment = Alignment.CenterHorizontally) {
        Box(Modifier.size(80.dp).gGlass(GGlassDensity.Thin, RoundedCornerShape(GRadius.row)), contentAlignment = Alignment.Center) {
            GIcon(icon, size = 32f, weight = FontWeight.Light, color = colors.textSecondary)
        }
        Column(horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Text(title, style = G.type.title3, color = colors.textPrimary, textAlign = TextAlign.Center, modifier = Modifier.semantics { heading() })
            Text(message, style = G.type.subheadline, color = colors.textSecondary, textAlign = TextAlign.Center,
                modifier = Modifier.widthIn(max = 320.dp))
        }
        if (actionTitle != null && action != null) GButton(actionTitle, action, variant = GButtonVariant.Primary, icon = actionIcon)
    }
}
