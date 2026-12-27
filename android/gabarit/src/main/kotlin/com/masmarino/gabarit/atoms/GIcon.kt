package com.masmarino.gabarit

import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.role
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.drawText
import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.text.style.LineHeightStyle
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

private val phosphor = FontFamily(Font(R.font.phosphor))
private val phosphorFill = FontFamily(Font(R.font.phosphor_fill))

/** An icon by its name (`"bell"`, `"lock.fill"`), `size` in points; hidden from screen readers without a `description`. */
@Composable
fun GIcon(name: String, modifier: Modifier = Modifier, size: Float = 17f, color: Color = LocalContentColor.current,
          weight: FontWeight = FontWeight.Normal, description: String? = null) {
    val glyph = GSymbols.glyph(name) ?: GSymbols.glyph("questionmark") ?: return
    Text(glyph.first.toString(), color = color, fontFamily = if (glyph.second) phosphorFill else phosphor, fontWeight = weight,
        fontSize = (size * 1.25f).sp, lineHeight = (size * 1.25f).sp,
        modifier = modifier.then(if (description == null) Modifier.clearAndSetSemantics {}
        else Modifier.clearAndSetSemantics { contentDescription = description }))
}

/** An icon by its name, with the parameters of Material's `Icon`: 24 square unless the modifier sizes it. */
@Composable
fun GIcon(name: String, contentDescription: String?, modifier: Modifier = Modifier, tint: Color = LocalContentColor.current,
          weight: FontWeight = FontWeight.Normal) {
    val glyph = GSymbols.glyph(name) ?: GSymbols.glyph("questionmark")
    val measurer = rememberTextMeasurer()
    Spacer(
        modifier.size(24.dp)
            .then(if (contentDescription == null) Modifier.clearAndSetSemantics {}
            else Modifier.clearAndSetSemantics { this.contentDescription = contentDescription; role = Role.Image })
            .drawWithCache {
                val side = size.minDimension.toSp()
                val layout = glyph?.let {
                    measurer.measure(it.first.toString(), TextStyle(fontFamily = if (it.second) phosphorFill else phosphor, fontWeight = weight,
                        fontSize = side, lineHeight = side,
                        lineHeightStyle = LineHeightStyle(LineHeightStyle.Alignment.Center, LineHeightStyle.Trim.Both)))
                }
                onDrawBehind {
                    if (layout != null) drawText(layout, tint, Offset((size.width - layout.size.width) / 2f, (size.height - layout.size.height) / 2f))
                }
            },
    )
}
