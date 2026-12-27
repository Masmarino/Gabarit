package com.masmarino.gabarit

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.ProvideTextStyle
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.text
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp

/** A card's row, to touch if `onClick`. `leading`: in place of the icon; `divider`: the fine line under it. */
@Composable
fun GFormRow(
    title: String,
    modifier: Modifier = Modifier,
    detail: String? = null,
    icon: String? = null,
    destructive: Boolean = false,
    divider: Boolean = false,
    enabled: Boolean = true,
    onClick: (() -> Unit)? = null,
    leading: (@Composable () -> Unit)? = null,
    trailing: @Composable RowScope.() -> Unit = {},
) {
    val colors = G.colors
    val tint = if (destructive) colors.errorText else colors.textPrimary
    Row(
        modifier.fillMaxWidth().gRowDivider(divider).alpha(if (enabled) 1f else GOpacity.disabled)
            .then(if (onClick != null) Modifier.clickable(enabled = enabled, role = Role.Button, onClick = onClick) else Modifier)
            .heightIn(min = GFormMetrics.rowHeight).padding(GFormMetrics.rowPadding),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        if (leading != null) leading()
        else if (icon != null) Box(Modifier.size(24.dp), contentAlignment = Alignment.Center) {
            GIcon(icon, size = 17f, color = if (destructive) tint else colors.textSecondary)
        }
        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
            Text(title, style = G.type.body, color = tint)
            if (detail != null) Text(detail, style = G.type.footnote, color = colors.textDiscret)
        }
        CompositionLocalProvider(LocalContentColor provides colors.textSecondary) {
            ProvideTextStyle(G.type.body.copy(color = colors.textSecondary)) { trailing() }
        }
    }
}

/** A choice among a card's rows, ticked if it is the current one. `leading`: a picture before it. */
@Composable
fun GChoiceRow(title: String, selected: Boolean, onClick: () -> Unit, modifier: Modifier = Modifier, divider: Boolean = false,
               leading: (@Composable () -> Unit)? = null) {
    val colors = G.colors
    Row(
        modifier.fillMaxWidth().gRowDivider(divider).semantics { this.selected = selected }
            .clickable(role = Role.RadioButton, onClick = onClick)
            .heightIn(min = GFormMetrics.rowHeight).padding(GFormMetrics.rowPadding),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        if (leading != null) leading()
        Text(title, style = G.type.body, color = colors.textPrimary, modifier = Modifier.weight(1f))
        if (selected) GIcon("checkmark", size = 15f, weight = FontWeight.SemiBold, color = colors.accent)
    }
}

/** A row that opens a page: its coloured tile, its name, its value. `warns`: the value in the warning's colour. */
@Composable
fun GMenuRow(title: String, icon: String, color: Color, value: String? = null, warns: Boolean = false, detail: String? = null, onClick: () -> Unit) {
    val colors = G.colors
    Row(
        Modifier.fillMaxWidth().clickable(role = Role.Button, onClick = onClick).heightIn(min = 52.dp).padding(horizontal = 16.dp, vertical = 8.dp),
        verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        GIconTile(icon, color)
        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
            Text(title, style = G.type.body, color = colors.textPrimary)
            if (detail != null) Text(detail, style = G.type.footnote, color = colors.textDiscret)
        }
        if (value != null) Text(value, style = G.type.body, color = if (warns) GTone.Warning.text else colors.textSecondary, maxLines = 1)
        GIcon("chevron.right", size = 13f, color = colors.textDiscret)
    }
}

/** A row of a form's card: what it holds, 44 high at least, 16 on the sides. */
@Composable
fun GRow(modifier: Modifier = Modifier, content: @Composable () -> Unit) {
    Box(modifier.fillMaxWidth().heightIn(min = GFormMetrics.rowHeight).padding(horizontal = 16.dp, vertical = 8.dp),
        contentAlignment = Alignment.CenterStart) { content() }
}

/** A value and its title: the title on the left, the value on the right, more discreet (said together). */
@Composable
fun GValueRow(title: String, value: String) {
    GRow(Modifier.semantics(mergeDescendants = true) {}) {
        Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp)) {
            Text(title, style = G.type.body, color = G.colors.textPrimary, modifier = Modifier.weight(1f))
            Text(value, style = G.type.body.copy(fontFeatureSettings = "tnum"), color = G.colors.textSecondary)
        }
    }
}

/** A card's clickable row: its text in rust (red if it destroys), full width; the track's grey while pressed. */
@Composable
fun GRowButton(title: String, onClick: () -> Unit, destructive: Boolean = false, enabled: Boolean = true) {
    val colors = G.colors
    val interaction = remember { MutableInteractionSource() }
    val pressed by interaction.collectIsPressedAsState()
    Box(Modifier.fillMaxWidth().heightIn(min = GFormMetrics.rowHeight).background(if (pressed) colors.rowHover else Color.Transparent)
        .alpha(if (enabled) 1f else GOpacity.disabled)
        .clickable(interaction, indication = null, enabled = enabled, role = Role.Button, onClick = onClick)
        .padding(horizontal = 16.dp, vertical = 8.dp), contentAlignment = Alignment.CenterStart) {
        Text(title, style = G.type.body, color = if (destructive) colors.errorText else colors.accentText)
    }
}
