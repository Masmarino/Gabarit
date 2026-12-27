package com.masmarino.gabarit

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.zIndex

/** The call that goes on while one is elsewhere in the app. `content`: a row of `GBarToggle` under it. */
@Composable
fun GCallBar(title: String, detail: String, connected: Boolean, openTitle: String, onOpen: () -> Unit, microphone: Boolean, microphoneTitle: String, onMicrophone: () -> Unit,
             leaveTitle: String, onLeave: () -> Unit, modifier: Modifier = Modifier, canSpeak: Boolean = true, backdrop: GBackdrop? = null, content: @Composable () -> Unit) {
    val colors = G.colors
    Column(modifier.fillMaxWidth().padding(horizontal = 12.dp).height(96.dp).zIndex(1f).gLiquidGlass(RoundedCornerShape(GRadius.glass), backdrop).padding(horizontal = 14.dp),
        verticalArrangement = Arrangement.spacedBy(8.dp, Alignment.CenterVertically)) {
        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
            Row(Modifier.weight(1f).clickable(role = Role.Button, onClickLabel = openTitle, onClick = onOpen),
                verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                GIcon("waveform", null, tint = if (connected) GPalette.patina400 else GPalette.amber400, modifier = Modifier.size(18.dp))
                Column(Modifier.weight(1f)) {
                    Text(title, style = G.type.callout.copy(fontWeight = FontWeight.SemiBold), color = colors.ink, maxLines = 1, overflow = TextOverflow.Ellipsis)
                    Text(detail, style = G.type.caption2, color = colors.ink2, maxLines = 1, overflow = TextOverflow.Ellipsis)
                }
            }
            Box(Modifier.size(36.dp).clip(CircleShape).clickable(enabled = canSpeak, role = Role.Button, onClickLabel = microphoneTitle, onClick = onMicrophone),
                contentAlignment = Alignment.Center) {
                GIcon(if (microphone) "mic" else "mic.slash", null, tint = if (microphone) colors.ink else GPalette.red400, modifier = Modifier.size(18.dp))
            }
            Box(Modifier.size(36.dp).clip(CircleShape).background(GPalette.red600).clickable(role = Role.Button, onClickLabel = leaveTitle, onClick = onLeave),
                contentAlignment = Alignment.Center) {
                GIcon("phone.down.fill", null, tint = Color.White, modifier = Modifier.size(18.dp))
            }
        }
        content()
    }
}
