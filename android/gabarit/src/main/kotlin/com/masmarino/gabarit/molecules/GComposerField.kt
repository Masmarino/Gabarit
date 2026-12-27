package com.masmarino.gabarit

import androidx.compose.foundation.ScrollState
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.text.input.InputTransformation
import androidx.compose.foundation.text.input.OutputTransformation
import androidx.compose.foundation.text.input.TextFieldLineLimits
import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.semantics.text
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/** The field where a message is written. `overlay`: laid on the text (custom emojis); `promptLines`: 1 cuts a long prompt. */
@Composable
fun GComposerField(state: TextFieldState, prompt: String, minHeight: Dp, modifier: Modifier = Modifier, backdrop: GBackdrop? = null, maxLines: Int = 6,
                   promptLines: Int = Int.MAX_VALUE, inputTransformation: InputTransformation? = null, outputTransformation: OutputTransformation? = null,
                   onTextLayout: (Density.(getResult: () -> TextLayoutResult?) -> Unit)? = null, scrollState: ScrollState = rememberScrollState(),
                   receive: Modifier = Modifier, overlay: (@Composable BoxScope.() -> Unit)? = null) {
    val colors = G.colors
    BasicTextField(
        state,
        modifier.heightIn(min = minHeight).gLiquidGlass(RoundedCornerShape(minHeight / 2), backdrop, keepGlass = true).then(receive),
        textStyle = G.type.body.copy(color = colors.textPrimary),
        // A capital at the start of a sentence, and again once the field is emptied (the message sent).
        keyboardOptions = KeyboardOptions(capitalization = KeyboardCapitalization.Sentences),
        lineLimits = TextFieldLineLimits.MultiLine(maxHeightInLines = maxLines),
        inputTransformation = inputTransformation,
        outputTransformation = outputTransformation,
        onTextLayout = onTextLayout,
        scrollState = scrollState,
        cursorBrush = SolidColor(colors.accent),
        decorator = { field ->
            Box(Modifier.padding(horizontal = 16.dp, vertical = 11.dp), contentAlignment = Alignment.CenterStart) {
                if (state.text.isEmpty()) Text(prompt, style = G.type.body, color = colors.textDiscret, maxLines = promptLines, overflow = TextOverflow.Ellipsis)
                if (overlay == null) field()
                else Box {
                    field()
                    Box(Modifier.matchParentSize().clipToBounds(), content = overlay)
                }
            }
        },
    )
}
