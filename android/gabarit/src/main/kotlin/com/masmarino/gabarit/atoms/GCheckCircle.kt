package com.masmarino.gabarit

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.semantics.toggleableState
import androidx.compose.ui.state.ToggleableState
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/** The circle, ticked or not, at the end of a row of several choices; the row then says whether it is ticked. */
@Composable
fun GCheckCircle(checked: Boolean, modifier: Modifier = Modifier, color: Color = G.colors.accent) {
    GIcon(if (checked) "checkmark.circle" else "circle", null, tint = if (checked) color else G.colors.textDiscret,
        modifier = modifier.semantics { toggleableState = ToggleableState(checked) })
}

/** A round check laid on a line of text being written, `size` across. `state`: what the screen reader says of it. */
@Composable
fun GInlineCheck(checked: Boolean, description: String, state: String, size: Dp, modifier: Modifier = Modifier, onToggle: () -> Unit) {
    Box(modifier.size(size)
        .then(if (checked) Modifier.background(G.colors.accent, CircleShape) else Modifier.border(1.5.dp, G.colors.textDiscret, CircleShape))
        .toggleable(value = checked, role = Role.Checkbox) { onToggle() }
        .semantics { contentDescription = description; stateDescription = state }, contentAlignment = Alignment.Center) {
        if (checked) GIcon("checkmark", null, tint = Color.White, modifier = Modifier.size(size * 0.6f))
    }
}
