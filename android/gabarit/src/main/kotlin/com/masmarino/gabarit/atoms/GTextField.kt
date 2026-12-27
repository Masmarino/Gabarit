package com.masmarino.gabarit

import androidx.compose.foundation.border
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsFocusedAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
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
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.error
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.VisualTransformation
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp

/** A field without its title. `icon`: before the text; `keyboardActions`: in place of `onSubmit`. */
@Composable
fun GFieldFrame(
    value: String,
    onValueChange: (String) -> Unit,
    modifier: Modifier = Modifier,
    prompt: String = "",
    singleLine: Boolean = true,
    enabled: Boolean = true,
    keyboardOptions: KeyboardOptions = KeyboardOptions.Default,
    onSubmit: (() -> Unit)? = null,
    icon: String? = null,
    isError: Boolean = false,
    minLines: Int = if (singleLine) 1 else 3,
    maxLines: Int = if (singleLine) 1 else 8,
    textStyle: TextStyle = G.type.body,
    keyboardActions: KeyboardActions? = null,
    visualTransformation: VisualTransformation = VisualTransformation.None,
) {
    val colors = G.colors
    val shape = RoundedCornerShape(if (singleLine && maxLines <= 1) GRadius.pill else GRadius.row)
    val interaction = remember { MutableInteractionSource() }
    val focused by interaction.collectIsFocusedAsState()
    val submit = { onSubmit?.invoke(); Unit }
    val contrast = G.highContrast
    BasicTextField(
        value, onValueChange, modifier.fillMaxWidth().alpha(if (enabled) 1f else GOpacity.disabled),
        enabled = enabled, singleLine = singleLine, minLines = minLines, maxLines = maxLines,
        interactionSource = interaction, keyboardOptions = keyboardOptions, visualTransformation = visualTransformation,
        keyboardActions = keyboardActions ?: KeyboardActions(onDone = { submit() }, onGo = { submit() }, onSend = { submit() }, onSearch = { submit() }),
        textStyle = textStyle.copy(color = colors.textPrimary), cursorBrush = SolidColor(colors.accent),
        decorationBox = { field ->
            val rim = when {
                isError -> colors.error
                focused -> colors.accent
                else -> colors.ink3
            }
            val marked = focused || isError
            val frame = Modifier.gGlassHollow(shape)
                .then(if (marked || contrast) Modifier.border(if (marked) 1.5.dp else 1.dp, rim, shape) else Modifier)
            Row(Modifier.fillMaxWidth().heightIn(min = GControlMetrics.height).then(frame)
                .padding(horizontal = 14.dp, vertical = 6.dp), verticalAlignment = if (singleLine) Alignment.CenterVertically else Alignment.Top,
                horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                if (icon != null) GIcon(icon, size = 15f, color = colors.textDiscret)
                Box(Modifier.weight(1f), contentAlignment = Alignment.CenterStart) {
                    if (value.isEmpty() && prompt.isNotEmpty()) {
                        Text(prompt, style = textStyle, color = colors.textDiscret, maxLines = maxLines, overflow = TextOverflow.Ellipsis)
                    }
                    field()
                }
            }
        },
    )
}

/** `footer`: a sentence below, the error's if `isError`; `trailing`: a button at the field's end. */
@Composable
fun GTextField(
    title: String,
    value: String,
    onValueChange: (String) -> Unit,
    modifier: Modifier = Modifier,
    prompt: String = "",
    singleLine: Boolean = true,
    enabled: Boolean = true,
    keyboardOptions: KeyboardOptions = KeyboardOptions.Default,
    onSubmit: (() -> Unit)? = null,
    footer: String? = null,
    isError: Boolean = false,
    minLines: Int = if (singleLine) 1 else 3,
    maxLines: Int = if (singleLine) 1 else 8,
    textStyle: TextStyle = G.type.body,
    keyboardActions: KeyboardActions? = null,
    visualTransformation: VisualTransformation = VisualTransformation.None,
    trailing: @Composable RowScope.() -> Unit = {},
) {
    val colors = G.colors
    Column(modifier.fillMaxWidth().padding(vertical = 2.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
        if (title.isNotEmpty()) {
            Text(title, style = G.type.caption.copy(fontWeight = FontWeight.SemiBold), color = colors.textSecondary,
                modifier = Modifier.clearAndSetSemantics {})
        }
        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            GFieldFrame(value, onValueChange, Modifier.weight(1f).semantics {
                contentDescription = title
                if (isError && footer != null) error(footer)
            }, prompt, singleLine, enabled, keyboardOptions, onSubmit, isError = isError, minLines = minLines, maxLines = maxLines,
                textStyle = textStyle, keyboardActions = keyboardActions, visualTransformation = visualTransformation)
            trailing()
        }
        if (footer != null) Text(footer, style = G.type.caption, color = if (isError) colors.errorText else colors.textDiscret)
    }
}
