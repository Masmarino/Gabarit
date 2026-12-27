package com.masmarino.gabarit

import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.animateDpAsState
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp

/** Where one is among pages: a dash for each, the current one longer and in the accent. */
@Composable
internal fun GPageDashes(count: Int, index: Int, description: String, modifier: Modifier = Modifier) {
    Row(modifier.semantics { contentDescription = description }, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
        repeat(count) { page ->
            val width by animateDpAsState(if (page == index) 22.dp else 8.dp, label = "dash")
            val color by animateColorAsState(if (page == index) G.colors.accent else G.colors.track, label = "dash")
            Box(Modifier.width(width).height(4.dp).background(color, RoundedCornerShape(2.dp)))
        }
    }
}

/** A dot for each picture of a stack, the current one in the ink. Hidden from screen readers. */
@Composable
internal fun GPageDots(count: Int, index: Int, modifier: Modifier = Modifier) {
    Row(modifier.clearAndSetSemantics { }, horizontalArrangement = Arrangement.spacedBy(5.dp, Alignment.CenterHorizontally)) {
        repeat(count) { page -> GDot(if (page == index) G.colors.textPrimary else G.colors.textDiscret.copy(alpha = 0.4f), size = 5.dp) }
    }
}
