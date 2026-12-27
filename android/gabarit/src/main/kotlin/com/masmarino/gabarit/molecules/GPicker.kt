package com.masmarino.gabarit

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp

@Composable
private fun <T> GChips(options: List<T>, selection: T, title: (T) -> String, onSelect: (T) -> Unit, modifier: Modifier = Modifier) {
    Row(modifier, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
        options.forEach { option -> GChip(title(option), option == selection) { onSelect(option) } }
    }
}

enum class GPickerStyle { Menu, Chips }

/** A titled choice: the title (and its sentence) on the left, the menu or the chips on the right. */
@Composable
fun <T> GPicker(title: String, options: List<T>, selection: T, optionTitle: (T) -> String, onSelect: (T) -> Unit,
                modifier: Modifier = Modifier, style: GPickerStyle = GPickerStyle.Menu, detail: String? = null) {
    val colors = G.colors
    val label = @Composable {
        // Said once, by the control.
        Column(Modifier.clearAndSetSemantics {}, verticalArrangement = Arrangement.spacedBy(2.dp)) {
            Text(title, style = G.type.body, color = colors.textPrimary)
            if (detail != null) Text(detail, style = G.type.caption, color = colors.textDiscret)
        }
    }
    when (style) {
        GPickerStyle.Menu -> Row(modifier.fillMaxWidth().heightIn(min = GControlMetrics.touchTarget),
            verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp)) {
            Box(Modifier.weight(1f)) { label() }
            GMenuField(options, selection, optionTitle, onSelect, label = title)
        }
        // Chips always below their title: the rows of a card line up, whatever their width.
        GPickerStyle.Chips -> Column(modifier.fillMaxWidth().heightIn(min = GControlMetrics.touchTarget), verticalArrangement = Arrangement.spacedBy(10.dp)) {
            label()
            GChips(options, selection, optionTitle, onSelect, Modifier.semantics { contentDescription = title })
        }
    }
}
