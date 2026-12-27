package com.masmarino.gabarit

import android.graphics.ColorMatrix
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.RenderEffect
import androidx.compose.ui.graphics.asComposeRenderEffect
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

private val dimmed: RenderEffect by lazy {
    android.graphics.RenderEffect.createColorFilterEffect(android.graphics.ColorMatrixColorFilter(ColorMatrix().apply { setSaturation(0.35f) })).asComposeRenderEffect()
}

/** The size of a `GRailTile`: at rest, open, and the corner it has at rest. */
object GRailTileMetrics {
    val size = 46.dp
    val openSize = 54.dp
    val radius = 14.dp

    /** The same shape at any size: the corner follows the side. */
    fun radius(side: Dp): Dp = radius * (side / size)
}

/** A place in a rail. `quiet`: nothing new there; `live`: people talk in it; `glow`: its light once open; `grows`: false in a folder. */
@Composable
fun GRailTile(open: Boolean, modifier: Modifier = Modifier, size: Dp = GRailTileMetrics.size, count: Int = 0, mention: Boolean = false,
              mentionDescription: String? = null, quiet: Boolean = false, live: Boolean = false, glow: Color? = null, grows: Boolean = true,
              content: @Composable BoxScope.() -> Unit) {
    val small = size < GRailTileMetrics.size
    val ring by animateFloatAsState(if (open) 1f else 0f, GMotion.smooth(), label = "ring")
    val light by animateFloatAsState(if (quiet && !open) 0f else 1f, GMotion.smooth(), label = "light")
    val side = if (small || !grows) size else size + (GRailTileMetrics.openSize - GRailTileMetrics.size) * ring
    val radius = GRailTileMetrics.radius(side)
    val shape = RoundedCornerShape(radius)
    Box(modifier.size(side)) {
        if (ring > 0f && glow != null) Box(Modifier.matchParentSize().graphicsLayer { alpha = ring }
            .shadow(14.dp, shape, clip = false, ambientColor = glow, spotColor = glow))
        Box(Modifier.matchParentSize().graphicsLayer {
            alpha = 0.5f + 0.5f * light
            if (light < 1f) renderEffect = dimmed
        }.clip(shape), contentAlignment = Alignment.Center, content = content)
        if (ring > 0f) Box(Modifier.matchParentSize().graphicsLayer { alpha = ring }.drawBehind {
            val gap = 3.5.dp.toPx()
            val line = 2.dp.toPx()
            drawRoundRect(Color.White, topLeft = Offset(-gap + line / 2, -gap + line / 2),
                size = Size(this.size.width + 2 * gap - line, this.size.height + 2 * gap - line),
                cornerRadius = CornerRadius((radius + 3.5.dp).toPx() - line / 2), style = Stroke(line))
        })
        when {
            count > 0 -> Box(Modifier.align(Alignment.TopEnd).offset(x = 5.dp, y = (-5).dp).heightIn(min = 18.dp).widthIn(min = 18.dp)
                .background(G.colors.accent, CircleShape).padding(horizontal = 5.dp), contentAlignment = Alignment.Center) {
                Text(gBadgeText(count), color = G.onAccent, fontSize = 11.sp, lineHeight = 13.sp, fontWeight = FontWeight.Bold)
            }
            mention -> Box(Modifier.align(Alignment.TopEnd).offset(x = 5.dp, y = (-5).dp)) {
                GMentionBadge(size = if (small) 15.dp else 18.dp, description = mentionDescription)
            }
        }
        if (live) Box(Modifier.align(Alignment.BottomCenter).offset(y = 6.dp).size(if (small) 20.dp else 24.dp, if (small) 11.dp else 13.dp)
            .background(G.colors.success, CircleShape), contentAlignment = Alignment.Center) {
            GIcon("waveform", null, tint = Color.White, modifier = Modifier.size(if (small) 8.dp else 10.dp))
        }
    }
}
