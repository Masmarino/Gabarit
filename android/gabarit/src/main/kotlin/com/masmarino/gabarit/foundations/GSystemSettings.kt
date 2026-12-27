package com.masmarino.gabarit

import android.app.UiModeManager
import android.content.Context
import android.os.Build
import android.os.PowerManager
import android.provider.Settings
import androidx.compose.runtime.Composable
import androidx.compose.runtime.ReadOnlyComposable
import androidx.compose.ui.platform.LocalContext

/** Whether the system's animations are off. */
@Composable
@ReadOnlyComposable
fun gReduceMotion(): Boolean =
    Settings.Global.getFloat(LocalContext.current.contentResolver, Settings.Global.ANIMATOR_DURATION_SCALE, 1f) == 0f

/** Android has no setting to reduce transparency: the battery saver stands for it. */
@Composable
@ReadOnlyComposable
internal fun gSystemReduceTransparency(): Boolean {
    val power = LocalContext.current.getSystemService(Context.POWER_SERVICE) as? PowerManager
    return power?.isPowerSaveMode == true
}

@Composable
@ReadOnlyComposable
internal fun gSystemHighContrast(): Boolean {
    val context = LocalContext.current
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE) {
        val ui = context.getSystemService(Context.UI_MODE_SERVICE) as? UiModeManager
        if ((ui?.contrast ?: 0f) > 0f) return true
    }
    // Readable, though absent from the public API.
    return Settings.Secure.getInt(context.contentResolver, "high_text_contrast_enabled", 0) == 1
}
