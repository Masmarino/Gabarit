package com.masmarino.gabarit

import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.ui.unit.dp

/** A form's margins and spacing. */
object GFormMetrics {
    val pageMargin = 20.dp
    val sectionSpacing = 28.dp
    val rowHeight = GControlMetrics.touchTarget
    val rowPadding = PaddingValues(horizontal = 16.dp, vertical = 10.dp)
}

/** Whether what is below lies in a form's card. */
internal val LocalGFormCard = compositionLocalOf { false }

/** Whether rows draw their fine line; `GFormSection(separated = true)` sets it. */
internal val LocalGRowDividers = compositionLocalOf { false }
