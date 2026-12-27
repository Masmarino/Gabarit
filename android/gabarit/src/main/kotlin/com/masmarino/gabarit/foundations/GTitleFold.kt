package com.masmarino.gabarit

import androidx.compose.runtime.Stable
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.input.nestedscroll.NestedScrollConnection
import androidx.compose.ui.input.nestedscroll.NestedScrollSource

/** How far a page's large title has risen, and what makes it rise. */
@Stable
class GTitleFold(private val active: () -> Boolean = { true }) {
    /** In pixels, from 0 (the whole title) to `run`. */
    var folded by mutableFloatStateOf(0f)
        internal set
    internal var title by mutableStateOf("")
    internal var run = 0f
    internal var threshold by mutableFloatStateOf(Float.MAX_VALUE)
    val small by derivedStateOf { folded > 0f && folded >= threshold }
    /** The page really scrolls: one shorter than the screen keeps its title. */
    private var scrolls = false

    internal fun forget() { folded = 0f; run = 0f; threshold = Float.MAX_VALUE; title = ""; scrolls = false }

    val connection = object : NestedScrollConnection {
        // Down the page: the title goes first, then the list scrolls.
        override fun onPreScroll(available: Offset, source: NestedScrollSource): Offset {
            if (available.y >= 0f || !scrolls || !active() || folded >= run) return Offset.Zero
            val before = folded
            folded = (before - available.y).coerceAtMost(run)
            return Offset(0f, before - folded)
        }

        // Up the page: the list comes back to its start, then the title comes down.
        override fun onPostScroll(consumed: Offset, available: Offset, source: NestedScrollSource): Offset {
            if (consumed.y < 0f) scrolls = true
            else if (available.y < 0f && folded == 0f) scrolls = false
            if (available.y <= 0f || folded <= 0f) return Offset.Zero
            val before = folded
            folded = (before - available.y).coerceAtLeast(0f)
            return Offset(0f, before - folded)
        }
    }
}

/** The page one is on, if its title can fold. */
val LocalGTitleFold = compositionLocalOf<GTitleFold?> { null }
