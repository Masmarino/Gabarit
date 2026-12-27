package com.masmarino.gabarit

import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp

/** An alert. `content`: in place of `message`. */
@Composable
fun GAlert(title: String?, onDismiss: () -> Unit, confirm: @Composable () -> Unit, modifier: Modifier = Modifier, message: String? = null,
           dismiss: (@Composable () -> Unit)? = null, content: (@Composable ColumnScope.() -> Unit)? = null) {
    val colors = G.colors
    AlertDialog(onDismissRequest = onDismiss, confirmButton = confirm, modifier = modifier.border(gLiquidBorder(), RoundedCornerShape(GRadius.glass)),
        dismissButton = dismiss,
        containerColor = G.surfaceOpaque, shape = RoundedCornerShape(GRadius.glass), tonalElevation = 0.dp,
        title = if (title.isNullOrEmpty()) null else ({ Text(title, style = G.type.title3, color = colors.textPrimary) }),
        text = if (message == null && content == null) null else ({
            Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                if (message != null) Text(message, style = G.type.body, color = colors.textSecondary)
                content?.invoke(this)
            }
        }))
}
