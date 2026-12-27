package com.masmarino.gabarit

import androidx.compose.foundation.LocalIndication
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.toggleableState
import androidx.compose.ui.state.ToggleableState
import androidx.compose.ui.unit.dp

/** A switch and its title: the whole row is touched, `contentPadding` included. */
@Composable
fun GToggleRow(title: String, isOn: Boolean, onChange: (Boolean) -> Unit, modifier: Modifier = Modifier, detail: String? = null,
               enabled: Boolean = true, contentPadding: PaddingValues = PaddingValues(0.dp)) {
    val colors = G.colors
    val interaction = remember { MutableInteractionSource() }
    Row(
        modifier.fillMaxWidth().heightIn(min = GControlMetrics.touchTarget)
            .alpha(if (enabled) 1f else GOpacity.disabled)
            .clickable(interaction, LocalIndication.current, enabled = enabled, role = Role.Switch) { onChange(!isOn) }
            .semantics(mergeDescendants = true) { toggleableState = ToggleableState(isOn) }
            .padding(contentPadding),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
            Text(title, style = G.type.body, color = colors.textPrimary)
            if (detail != null) Text(detail, style = G.type.caption, color = colors.textDiscret)
        }
        GSwitch(isOn, pressed = interaction.gPressed())
    }
}

/** A `GToggleRow` with the margins of a form's card. */
@Composable
fun GFormToggleRow(title: String, isOn: Boolean, onChange: (Boolean) -> Unit, detail: String? = null, enabled: Boolean = true) =
    GToggleRow(title, isOn, onChange, detail = detail, enabled = enabled, contentPadding = GFormMetrics.rowPadding)
