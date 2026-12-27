package com.masmarino.gabarit

import androidx.compose.ui.graphics.Color

/** This colour at `share` of its own opacity: what is already see-through stays so. */
fun Color.faded(share: Float): Color = copy(alpha = alpha * share)
