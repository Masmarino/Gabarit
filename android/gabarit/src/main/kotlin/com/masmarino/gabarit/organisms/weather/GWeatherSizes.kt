package com.masmarino.gabarit

import androidx.compose.runtime.Composable
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.sp

/** The sizes of the weather page, tighter on a phone than on a large tablet. Every one follows the text size of the system. */
internal data class GWeatherSizes(
    val large: Boolean, val name: Float, val detail: Float, val small: Float, val temperature: Float, val sentence: Float, val sky: Float,
    val moment: Float, val momentSymbol: Float, val hour: Float, val hourSymbol: Float, val high: Float, val low: Float, val rowSymbol: Float,
    val figure: Float,
) {
    companion object {
        private val phone = GWeatherSizes(false, 14f, 12f, 11f, 54f, 17f, 134f, 18f, 23f, 14f, 22f, 16f, 14f, 27f, 17f)
        private val tablet = GWeatherSizes(true, 15f, 13f, 12f, 72f, 22f, 160f, 23f, 30f, 15f, 26f, 17f, 15f, 30f, 18f)

        @Composable
        fun current(): GWeatherSizes {
            val screen = LocalConfiguration.current
            return if (screen.smallestScreenWidthDp >= 600 && screen.screenWidthDp >= 744) tablet else phone
        }

        /** Letters so large that nothing fits beside them. */
        val tall: Boolean @Composable get() = LocalConfiguration.current.fontScale >= 1.3f
    }
}

/** A length that grows and shrinks with the text size of the system. */
@Composable
fun gTextScaled(size: Float): Dp = with(LocalDensity.current) { size.sp.toDp() }
