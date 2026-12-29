package com.masmarino.gabarit

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/** What looks like a search field and opens the search page. `floating`: on liquid glass, over a page that scrolls under it. */
@Composable
fun GSearchLink(prompt: String, modifier: Modifier = Modifier, floating: Boolean = false, backdrop: GBackdrop? = null, onClick: () -> Unit) {
    val colors = G.colors
    val shape = if (floating) CircleShape else RoundedCornerShape(GRadius.lg)
    Row(modifier.fillMaxWidth().height(if (floating) 44.dp else 40.dp)
        .then(if (floating) Modifier.gLiquidGlass(shape, backdrop, shadow = false, keepGlass = true) else Modifier.background(colors.surface, shape).border(1.dp, colors.hairline, shape))
        .clip(shape).clickable(role = Role.Button, onClickLabel = prompt, onClick = onClick).padding(horizontal = if (floating) 16.dp else 12.dp),
        verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        GIcon("magnifyingglass", null, tint = colors.textSecondary, modifier = Modifier.size(18.dp))
        Text(prompt, style = G.type.body, color = colors.textDiscret, maxLines = 1, overflow = TextOverflow.Ellipsis)
    }
}

/** A line to write in, on a glass card, its icon in front (look for a note, caption a picture). */
@Composable
fun GGlassField(icon: String, prompt: String, value: String, onValueChange: (String) -> Unit, modifier: Modifier = Modifier, tint: Color = G.colors.accent,
                radius: Dp = 23.dp, padding: PaddingValues = PaddingValues(horizontal = 14.dp), minHeight: Dp = 46.dp, gap: Dp = 8.dp,
                keyboardOptions: KeyboardOptions = KeyboardOptions.Default, onSubmit: () -> Unit = {}) {
    val colors = G.colors
    Row(modifier.fillMaxWidth().heightIn(min = minHeight).gGlassCard(RoundedCornerShape(radius)).padding(padding),
        verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(gap)) {
        GIcon(icon, null, tint = tint, modifier = Modifier.size(20.dp))
        Box(Modifier.weight(1f)) {
            if (value.isEmpty()) Text(prompt, style = G.type.body, color = colors.textDiscret)
            BasicTextField(value, onValueChange, Modifier.fillMaxWidth(), singleLine = true, textStyle = G.type.body.copy(color = colors.textPrimary),
                cursorBrush = SolidColor(colors.accent), keyboardOptions = keyboardOptions,
                keyboardActions = KeyboardActions(onDone = { onSubmit() }, onSearch = { onSubmit() }))
        }
    }
}

/** A field over a picture or a video, white in its outline (answer a story). */
@Composable
fun GOverMediaField(prompt: String, value: String, onValueChange: (String) -> Unit, description: String, modifier: Modifier = Modifier,
                    onFocus: (Boolean) -> Unit = {}, onSend: () -> Unit) {
    Box(modifier.height(44.dp).border(1.dp, Color.White.copy(alpha = 0.6f), CircleShape).padding(horizontal = 16.dp), contentAlignment = Alignment.CenterStart) {
        if (value.isEmpty()) Text(prompt, style = G.type.body, color = Color.White.copy(alpha = 0.7f))
        BasicTextField(value, onValueChange, Modifier.fillMaxWidth().onFocusChanged { onFocus(it.isFocused) }.semantics { contentDescription = description },
            singleLine = true, textStyle = G.type.body.copy(color = Color.White), cursorBrush = SolidColor(Color.White),
            keyboardOptions = KeyboardOptions(capitalization = KeyboardCapitalization.Sentences, imeAction = ImeAction.Send),
            keyboardActions = KeyboardActions(onSend = { onSend() }))
    }
}
