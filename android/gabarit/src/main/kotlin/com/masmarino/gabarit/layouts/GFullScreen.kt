package com.masmarino.gabarit

import androidx.compose.runtime.Composable
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import androidx.compose.ui.window.SecureFlagPolicy

/** A window over everything, sheets and system bars included. `secure`: neither captured nor shown among the recent apps. */
@Composable
fun GFullScreen(onDismiss: () -> Unit, backCloses: Boolean = true, outsideCloses: Boolean = true, secure: Boolean = false, content: @Composable () -> Unit) {
    Dialog(onDismiss, DialogProperties(dismissOnBackPress = backCloses, dismissOnClickOutside = outsideCloses,
        securePolicy = if (secure) SecureFlagPolicy.SecureOn else SecureFlagPolicy.Inherit, usePlatformDefaultWidth = false, decorFitsSystemWindows = false),
        content)
}
