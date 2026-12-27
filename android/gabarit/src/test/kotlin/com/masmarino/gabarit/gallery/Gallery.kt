package com.masmarino.gabarit

import android.app.Application
import android.graphics.Bitmap
import android.graphics.Canvas
import android.os.Looper
import android.view.View
import android.view.WindowManager
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import java.io.File
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

internal data class Appearance(
    val name: String,
    val dark: Boolean,
    val ground: GGroundSpec? = null,
    val look: GButtonLook = GButtonLook.Glass,
    val sheet: GSheetMaterial = GSheetMaterial.Thick,
    val accessible: Boolean = false,
)

internal val Light = Appearance("light", dark = false)
internal val Dark = Appearance("dark", dark = true)
internal val Accented = Appearance("dore", dark = true, ground = GGrounds.dore)
internal val Ambience = Appearance("ambience", dark = false, look = GButtonLook.Capsule, sheet = GSheetMaterial.Ground,
    ground = GGroundSpec.ambience(listOf(Color(0xFF8FC7D9), Color(0xFFE8B7A0), Color(0xFFB9A7DB)), dark = false))
internal val Accessible = Appearance("accessible", dark = false, accessible = true)

private val everyAppearance = listOf(Light, Dark, Accented, Ambience)

/**
 * Draws a section of the gallery to build/galerie/<section>-<appearance>.png, dialogs and menus included. Nothing is
 * compared: the pictures are to be looked at. Robolectric draws in software, without the liquid glass's live blur.
 */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], application = Application::class, qualifiers = "w420dp-h900dp-xhdpi")
abstract class Gallery {
    internal fun draw(
        section: String,
        appearances: List<Appearance> = everyAppearance,
        padding: Dp = 16.dp,
        content: @Composable () -> Unit,
    ) = appearances.forEach { appearance ->
        val activity = Robolectric.buildActivity(ComponentActivity::class.java).setup()
        activity.get().actionBar?.hide()
        activity.get().setContent { Appeared(appearance, padding, content) }
        settle()
        save(picture(activity.get().window.decorView), "$section-${appearance.name}.png")
        activity.pause().stop().destroy()
    }

    internal fun drawColumn(
        section: String,
        appearances: List<Appearance> = everyAppearance,
        gap: Dp = 14.dp,
        content: @Composable ColumnScope.() -> Unit,
    ) = draw(section, appearances) { Column(verticalArrangement = Arrangement.spacedBy(gap), content = content) }

    @Composable
    private fun Appeared(appearance: Appearance, padding: Dp, content: @Composable () -> Unit) {
        GTheme(dark = appearance.dark, ground = appearance.ground, reduceTransparency = appearance.accessible,
            highContrast = appearance.accessible) {
            CompositionLocalProvider(LocalGButtonLook provides appearance.look, LocalGSheetMaterial provides appearance.sheet) {
                Box(Modifier.fillMaxSize().gPageGround().padding(padding)) { content() }
            }
        }
    }

    private fun settle() = repeat(FRAMES) {
        Thread.sleep(FRAME_MILLIS)
        shadowOf(Looper.getMainLooper()).idle()
    }

    private fun picture(root: View): Bitmap {
        val bitmap = Bitmap.createBitmap(root.width, root.height, Bitmap.Config.ARGB_8888)
        val canvas = Canvas(bitmap)
        windowViews().ifEmpty { listOf(root) }.forEach { view ->
            val place = IntArray(2).also(view::getLocationOnScreen)
            dim(view, canvas)
            canvas.save()
            canvas.translate(place[0].toFloat(), place[1].toFloat())
            view.draw(canvas)
            canvas.restore()
        }
        return bitmap
    }

    private fun dim(view: View, canvas: Canvas) {
        val window = view.layoutParams as? WindowManager.LayoutParams ?: return
        if (window.flags and WindowManager.LayoutParams.FLAG_DIM_BEHIND == 0) return
        canvas.drawColor(android.graphics.Color.argb((window.dimAmount * 255).toInt(), 0, 0, 0))
    }

    /** The views of every open window, the oldest first: a dialog or a menu is not in the activity's own view. */
    private fun windowViews(): List<View> {
        val type = Class.forName("android.view.WindowManagerGlobal")
        val global = type.getMethod("getInstance").invoke(null)
        val views = type.getDeclaredField("mViews").apply { isAccessible = true }.get(global)
        return (views as List<*>).filterIsInstance<View>().filter { it.isAttachedToWindow }
    }

    private fun save(bitmap: Bitmap, name: String) {
        val file = File("build/galerie").apply { mkdirs() }.resolve(name)
        file.outputStream().use { bitmap.compress(Bitmap.CompressFormat.PNG, 100, it) }
        System.getenv("GABARIT_GALLERY_COPY")?.let { copy -> file.copyTo(File(copy, "android-$name"), overwrite = true) }
    }

    private companion object {
        const val FRAMES = 40
        const val FRAME_MILLIS = 25L
    }
}

@Composable
internal fun Line(gap: Dp = 8.dp, content: @Composable RowScope.() -> Unit) =
    Row(Modifier.fillMaxWidth(), Arrangement.spacedBy(gap), Alignment.CenterVertically, content)

@Composable
internal fun Words(text: String) = Text(text, style = G.type.callout, color = G.colors.textPrimary)

@Composable
internal fun Card(content: @Composable ColumnScope.() -> Unit) = GGlass(Modifier.fillMaxWidth()) {
    Column(Modifier.padding(16.dp), Arrangement.spacedBy(12.dp), content = content)
}
