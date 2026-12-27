package com.masmarino.gabarit

import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.compositionLocalOf

/** Whether what is below lies in a sheet. */
val LocalGInSheet = compositionLocalOf { false }

/** Closes the sheet one is in; null outside a sheet. */
val LocalGSheetClose = compositionLocalOf<(() -> Unit)?> { null }

/** The corners of the sheet one is in, for what follows its edge; null outside a panel that rises from the bottom. */
val LocalGSheetShape = compositionLocalOf<RoundedCornerShape?> { null }

/** Whether the page is the first of its sheet; a stacked page shows the way back. */
val LocalGSheetRoot = compositionLocalOf { true }

/** Whether the page has no way back, as the first page of a pane beside its column. */
val LocalGNoBack = compositionLocalOf { false }
