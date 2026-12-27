package com.masmarino.gabarit

import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Paint
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.unit.dp
import org.junit.Test

class FoundationsGalleryTest : Gallery() {
    private val grounds = listOf(Light, Dark, Appearance("aurore", dark = true, ground = GGrounds.aurore), Accented, Ambience, Accessible)

    @Test fun glass() = drawColumn("foundations-glass", grounds) {
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            GGlassDensity.entries.forEach { density ->
                GGlass(Modifier.weight(1f).height(96.dp), density) {
                    Column(Modifier.padding(12.dp)) {
                        Text(density.name, style = G.type.headline, color = G.colors.ink)
                        Text("A long text reads on it.", style = G.type.footnote, color = G.colors.ink2)
                    }
                }
            }
        }
        GLiquidGlass(Modifier.fillMaxWidth().height(52.dp), contentAlignment = Alignment.Center) { Words("Flat liquid glass") }
        GLiquidGlass(Modifier.fillMaxWidth().height(52.dp), contentAlignment = Alignment.Center, keepGlass = true) { Words("Real liquid glass") }
        Box(Modifier.fillMaxWidth().height(52.dp).gGlassHollow(RoundedCornerShape(GRadius.md)), contentAlignment = Alignment.Center) { Words("A hollow") }
        Box(Modifier.fillMaxWidth().height(52.dp).gGlassLight(RoundedCornerShape(GRadius.md)), contentAlignment = Alignment.Center) { Words("The light alone") }
        Card {
            Words("In a card")
            Box(Modifier.fillMaxWidth().height(44.dp).gGlassHollow(RoundedCornerShape(GRadius.md)), contentAlignment = Alignment.Center) { Words("A hollow") }
        }
        Box(Modifier.fillMaxWidth().height(60.dp).gGroundFade())
    }

    @Test fun text() = drawColumn("foundations-text", listOf(Light, Dark), gap = 8.dp) {
        val type = G.type
        listOf("Large title" to type.largeTitle, "Title" to type.title, "Title 2" to type.title2, "Title 3" to type.title3,
            "Headline" to type.headline, "Subheadline" to type.subheadline, "Body" to type.body, "Callout" to type.callout,
            "Footnote" to type.footnote, "Caption" to type.caption, "Caption 2" to type.caption2, "Display" to type.display,
        ).forEach { (name, style) -> Text(name, style = style, color = G.colors.textPrimary) }
    }

    @Test fun scheme() = drawColumn("foundations-scheme") {
        listOf(false, true).forEach { dark -> GScheme(dark) { Card { Words(if (dark) "Always dark" else "Always light") } } }
    }

    @Test fun groundPhoto() = draw("foundations-ground-photo", listOf(Light, Dark), padding = 0.dp) {
        val photo = remember { samplePhoto() }
        GGround(Modifier.fillMaxSize(), image = photo) { OverPhoto() }
    }

    @Composable
    private fun OverPhoto() = Column(Modifier.fillMaxSize().padding(GSpacing.page), Arrangement.spacedBy(GSpacing.gap)) {
        Spacer(Modifier.height(120.dp))
        Card {
            Text("Snowshoes in the Vercors", style = G.type.headline, color = G.colors.ink)
            Text("The glass draws the photo's blurred copy.", style = G.type.body, color = G.colors.ink2)
        }
        GLiquidGlass(Modifier.fillMaxWidth().height(44.dp), contentAlignment = Alignment.Center) { Words("Flat") }
        GLiquidGlass(Modifier.fillMaxWidth().height(44.dp), contentAlignment = Alignment.Center, keepGlass = true) { Words("Real glass") }
    }

    private fun samplePhoto(): ImageBitmap {
        val bitmap = Bitmap.createBitmap(420, 900, Bitmap.Config.ARGB_8888)
        val canvas = Canvas(bitmap)
        val paint = Paint(Paint.ANTI_ALIAS_FLAG)
        listOf(0xFF2E5E8C, 0xFF7FB3D5, 0xFFE9D8A6, 0xFF5E8C4A, 0xFF2F4F2F).forEachIndexed { i, band ->
            canvas.drawRect(0f, i * 180f, 420f, (i + 1) * 180f, paint.apply { color = band.toInt() })
        }
        canvas.drawCircle(320f, 140f, 70f, paint.apply { color = 0xFFFF8A3D.toInt() })
        canvas.drawCircle(90f, 520f, 50f, paint.apply { color = 0xFFFFFFFF.toInt() })
        canvas.drawRect(40f, 620f, 380f, 660f, paint.apply { color = 0xFFB0303A.toInt() })
        return bitmap.asImageBitmap()
    }
}
