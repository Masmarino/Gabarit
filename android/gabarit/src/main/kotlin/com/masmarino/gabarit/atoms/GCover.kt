package com.masmarino.gabarit

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/** The corners of a cover of this size: they grow with it. `round`: an artist's portrait. */
fun gCoverShape(size: Dp, round: Boolean = false): Shape = if (round) CircleShape else RoundedCornerShape(size * 0.1f)

/** A record's cover, or its `symbol` when there is no `artwork`. */
@Composable
fun GCover(size: Dp, modifier: Modifier = Modifier, symbol: String = "music.note", round: Boolean = false, artwork: (@Composable BoxScope.() -> Unit)? = null) {
    Box(modifier.size(size).clip(gCoverShape(size, round)).background(G.colors.surface), contentAlignment = Alignment.Center) {
        GIcon(symbol, null, tint = G.colors.accentText, modifier = Modifier.size(size * 0.36f))
        if (artwork != null) Box(Modifier.fillMaxSize(), content = artwork)
    }
}

/** The glow a cover throws on the page, in one of its own colours. */
fun Modifier.gCoverGlow(size: Dp, glow: Color, round: Boolean = false): Modifier =
    shadow(22.dp, gCoverShape(size, round), clip = false, ambientColor = glow, spotColor = glow)

/** A rank in a chart, on the corner of a cover. */
@Composable
fun GRankDisc(rank: Int, modifier: Modifier = Modifier) = Box(modifier.size(18.dp).background(Color.Black.copy(alpha = 0.6f), CircleShape),
    contentAlignment = Alignment.Center) {
    Text("$rank", style = G.type.caption2.copy(fontWeight = FontWeight.Bold), color = Color.White)
}

/** A two-state control over a cover's colours (shuffle, repeat): white on a clear patch when on. `state`: its state, in words. */
@Composable
fun GMediaToggle(symbol: String, title: String, on: Boolean, state: String, onClick: () -> Unit, modifier: Modifier = Modifier) =
    Box(modifier.size(GControlMetrics.touchTarget).clickable(interactionSource = null, indication = null, role = Role.Button, onClick = onClick)
        .semantics { stateDescription = state }, contentAlignment = Alignment.Center) {
        Box(Modifier.size(40.dp, 34.dp).background(Color.White.copy(alpha = if (on) 0.22f else 0f), RoundedCornerShape(9.dp)), contentAlignment = Alignment.Center) {
            GIcon(symbol, title, tint = Color.White.copy(alpha = if (on) 1f else 0.6f), modifier = Modifier.size(22.dp))
        }
    }
