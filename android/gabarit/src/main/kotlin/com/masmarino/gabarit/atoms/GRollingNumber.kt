package com.masmarino.gabarit

import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.core.spring
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.layout.Row
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.key
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.text.TextStyle

/** A number that changes digit by digit, each sliding up or down; the digits keep one width. Read as a whole. */
@Composable
fun GRollingNumber(text: String, style: TextStyle, color: Color, modifier: Modifier = Modifier) {
    Row(modifier.clearAndSetSemantics { contentDescription = text }) {
        // From the right: a digit added on the left does not shift the others' animation.
        text.reversed().withIndex().reversed().forEach { (rank, character) ->
            key(rank) {
                AnimatedContent(character, transitionSpec = {
                    val down = targetState < initialState
                    (slideInVertically(spring(dampingRatio = 0.85f, stiffness = 500f)) { if (down) -it else it } + fadeIn()) togetherWith
                        (slideOutVertically(spring(dampingRatio = 0.85f, stiffness = 500f)) { if (down) it else -it } + fadeOut())
                }, label = "digit") { c ->
                    Text(c.toString(), style = style.copy(fontFeatureSettings = "tnum"), color = color)
                }
            }
        }
    }
}
