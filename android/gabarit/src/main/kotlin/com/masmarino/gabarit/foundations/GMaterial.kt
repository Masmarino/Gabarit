package com.masmarino.gabarit

import androidx.compose.material3.ColorScheme
import androidx.compose.material3.Typography
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.ui.graphics.Color

internal fun gMaterialColors(dark: Boolean, colors: GColors, surface: Color, onError: Color): ColorScheme =
    (if (dark) darkColorScheme() else lightColorScheme()).copy(
        primary = colors.primary, onPrimary = colors.onPrimary,
        secondary = colors.accent, onSecondary = colors.onPrimary,
        tertiary = colors.accentText,
        background = colors.background, onBackground = colors.textPrimary,
        surface = surface, onSurface = colors.textPrimary,
        surfaceVariant = colors.track, onSurfaceVariant = colors.textSecondary,
        surfaceContainer = surface, surfaceContainerLow = surface, surfaceContainerHigh = surface,
        surfaceContainerHighest = colors.track, surfaceContainerLowest = colors.background,
        outline = colors.border, outlineVariant = colors.hairline,
        error = colors.error, onError = onError,
        scrim = Color.Black.copy(alpha = 0.35f),
    )

internal fun gMaterialType(type: GTypography) = Typography(
    displayLarge = type.largeTitle, displayMedium = type.largeTitle, displaySmall = type.title,
    headlineLarge = type.title, headlineMedium = type.title2, headlineSmall = type.title3,
    titleLarge = type.title3, titleMedium = type.headline, titleSmall = type.subheadline,
    bodyLarge = type.body, bodyMedium = type.callout, bodySmall = type.footnote,
    labelLarge = type.callout, labelMedium = type.caption, labelSmall = type.caption2,
)
