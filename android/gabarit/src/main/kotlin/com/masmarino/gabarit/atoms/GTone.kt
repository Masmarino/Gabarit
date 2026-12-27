package com.masmarino.gabarit

import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color

/** The states (success, warning, error, information), rather than the system's colours. */
enum class GTone {
    Success, Warning, Error, Info;

    val base: Color
        @Composable get() = when (this) {
            Success -> G.colors.success
            Warning -> G.colors.warning
            Error -> G.colors.error
            Info -> G.colors.info
        }

    /** A badge's translucent ground in this state. */
    val tint: Color @Composable get() = base.copy(alpha = 0.14f)

    /** This state's text on the page: 4.5:1 at least. */
    val text: Color
        @Composable get() = when (this) {
            Success -> G.colors.successText
            Warning -> G.colors.warningText
            Error -> G.colors.errorText
            Info -> G.colors.infoText
        }

    val tintText: Color
        @Composable get() = when (this) {
            Success -> G.colors.successOnTint
            Warning -> G.colors.warningOnTint
            Error -> G.colors.errorOnTint
            Info -> G.colors.infoOnTint
        }
}
