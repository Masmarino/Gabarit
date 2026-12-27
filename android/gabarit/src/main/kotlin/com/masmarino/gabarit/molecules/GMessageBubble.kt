package com.masmarino.gabarit

import androidx.compose.foundation.background
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.unit.Dp

/** A message's bubble: every corner alike, the one by its author tighter on the last of a run. */
fun gBubbleShape(mine: Boolean, last: Boolean, radius: Dp = GRadius.lg, tail: Dp = GRadius.xs): RoundedCornerShape = RoundedCornerShape(
    topStart = radius, topEnd = radius,
    bottomStart = if (!mine && last) tail else radius,
    bottomEnd = if (mine && last) tail else radius,
)

/** The ground of a message: one's own in `own`, plain; the others' on a glass card, tinted when it speaks of one (`tint`). `own` null: another's. */
@Composable
fun Modifier.gBubbleGround(shape: Shape, own: Color?, tint: Color? = null): Modifier =
    (if (own != null) background(own, shape) else gGlassCard(shape, tint)).gBubbleRim(shape)
