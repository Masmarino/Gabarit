package com.masmarino.gabarit

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/** A table, rows of `GTableCell`, that scrolls sideways in its frame. */
@Composable
fun GTable(modifier: Modifier = Modifier, rows: @Composable ColumnScope.() -> Unit) {
    val shape = RoundedCornerShape(10.dp)
    Column(modifier.fillMaxWidth().padding(vertical = 4.dp).clip(shape).border(1.dp, G.colors.hairline, shape).horizontalScroll(rememberScrollState()), content = rows)
}

/** One of its cells, that opens to be written; `header`: in its first row. */
@Composable
fun GTableCell(header: Boolean, description: String, onClick: () -> Unit, modifier: Modifier = Modifier, width: Dp = 120.dp, content: @Composable () -> Unit) {
    Box(modifier.width(width).heightIn(min = 40.dp).background(if (header) G.colors.ink.copy(alpha = 0.06f) else Color.Transparent)
        .border(0.5.dp, G.colors.hairline).clickable(role = Role.Button, onClick = onClick).semantics { contentDescription = description }.padding(8.dp),
        contentAlignment = Alignment.CenterStart) { content() }
}
