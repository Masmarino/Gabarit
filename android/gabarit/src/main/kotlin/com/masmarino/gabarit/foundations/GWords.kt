package com.masmarino.gabarit

import androidx.compose.runtime.Immutable
import androidx.compose.runtime.staticCompositionLocalOf

/** Gabarit's own words, in the app's language. */
@Immutable
data class GWords(val close: String = "Close", val back: String = "Back", val save: String = "Save", val on: String = "On",
                  val clear: String = "Clear the search")

val LocalGWords = staticCompositionLocalOf { GWords() }

internal fun gBadgeText(count: Int): String = if (count > 99) "99+" else count.toString()
