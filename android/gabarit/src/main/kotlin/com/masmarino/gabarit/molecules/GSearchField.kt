package com.masmarino.gabarit

import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsFocusedAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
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
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.text
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.TextFieldValue
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp

/** A pill of liquid glass on the ground; a field in a form's card, or without `glass`. */
@Composable
fun GSearchField(value: String, onValueChange: (String) -> Unit, modifier: Modifier = Modifier, prompt: String = "", onSubmit: (() -> Unit)? = null,
                 glass: Boolean = !LocalGFormCard.current) {
    val described = modifier.semantics { if (prompt.isNotEmpty()) contentDescription = prompt }
    if (!glass) {
        GFieldFrame(value, onValueChange, described, prompt, keyboardOptions = KeyboardOptions(imeAction = ImeAction.Search),
            onSubmit = onSubmit, icon = "magnifyingglass")
        return
    }
    val colors = G.colors
    val interaction = remember { MutableInteractionSource() }
    val focused by interaction.collectIsFocusedAsState()
    BasicTextField(value, onValueChange, described.fillMaxWidth(), singleLine = true, interactionSource = interaction,
        keyboardOptions = KeyboardOptions(imeAction = ImeAction.Search), keyboardActions = KeyboardActions(onSearch = { onSubmit?.invoke() }),
        textStyle = G.type.body.copy(color = colors.ink), cursorBrush = SolidColor(colors.accent),
        decorationBox = { field ->
            GSearchFrame(value.isEmpty(), prompt, focused, null, field)
        })
}

/** The same search, holding its cursor. `onClear`: the cross that empties it. */
@Composable
fun GSearchField(value: TextFieldValue, onValueChange: (TextFieldValue) -> Unit, modifier: Modifier = Modifier, prompt: String = "",
                 onClear: (() -> Unit)? = null, onSubmit: (() -> Unit)? = null) {
    val colors = G.colors
    val interaction = remember { MutableInteractionSource() }
    val focused by interaction.collectIsFocusedAsState()
    BasicTextField(value, onValueChange, modifier.semantics { if (prompt.isNotEmpty()) contentDescription = prompt }.fillMaxWidth(),
        singleLine = true, interactionSource = interaction,
        keyboardOptions = KeyboardOptions(imeAction = ImeAction.Search), keyboardActions = KeyboardActions(onSearch = { onSubmit?.invoke() }),
        textStyle = G.type.body.copy(color = colors.ink), cursorBrush = SolidColor(colors.accent),
        decorationBox = { field -> GSearchFrame(value.text.isEmpty(), prompt, focused, onClear, field) })
}

@Composable
private fun GSearchFrame(empty: Boolean, prompt: String, focused: Boolean, onClear: (() -> Unit)?, field: @Composable () -> Unit) {
    val colors = G.colors
    val shape = RoundedCornerShape(GRadius.pill)
    Row(Modifier.fillMaxWidth().heightIn(min = GControlMetrics.height).gLiquidGlass(shape)
        .then(if (focused) Modifier.border(1.5.dp, colors.accent, shape) else Modifier)
        .padding(start = 14.dp, end = if (onClear != null && !empty) 4.dp else 14.dp),
        verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        GIcon("magnifyingglass", size = 15f, color = colors.ink2)
        Box(Modifier.weight(1f), contentAlignment = Alignment.CenterStart) {
            if (empty && prompt.isNotEmpty()) Text(prompt, style = G.type.body, color = colors.ink2, maxLines = 1, overflow = TextOverflow.Ellipsis)
            field()
        }
        if (onClear != null && !empty) {
            Box(Modifier.size(36.dp).clip(CircleShape).clickable(role = Role.Button, onClick = onClear), contentAlignment = Alignment.Center) {
                GIcon("xmark", LocalGWords.current.clear, Modifier.size(16.dp), tint = colors.ink2)
            }
        }
    }
}
