package com.masmarino.gabarit

import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp

/** The assistant's panel: a thick glass from under its bubble down to the foot of the screen, its light (`glow`) around it. It lets no touch through. */
@Composable
fun GAssistantPanel(glow: Color, modifier: Modifier = Modifier, content: @Composable ColumnScope.() -> Unit) {
    val shape = gSheetCorners(short = false)
    CompositionLocalProvider(LocalGInSheet provides true) {
        Column(modifier.fillMaxSize().shadow(18.dp, shape, ambientColor = glow.copy(alpha = 0.25f), spotColor = glow.copy(alpha = 0.25f))
            .gGlass(GGlassDensity.Thick, shape).clip(shape)
            .windowInsetsPadding(WindowInsets.navigationBars.only(WindowInsetsSides.Bottom))
            .clickable(remember { MutableInteractionSource() }, indication = null) {}, content = content)
    }
}
