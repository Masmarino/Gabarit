package com.masmarino.gabarit

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.unit.dp
import org.junit.Test

class AtomsGalleryTest : Gallery() {
    private val withContrast = listOf(Light, Dark, Accented, Ambience, Accessible)

    @Test fun buttons() = drawColumn("atoms-buttons", withContrast) {
        ButtonRows()
        Card { ButtonRows() }
        GSheetButton("Create the space", {})
        GSheetButton("Leave the space", {}, destructive = true)
        Line {
            GSheetBarButton("xmark", "Close") {}
            GBarButton("bell", "Notifications") {}
            GBarButton("bell.slash", "Muted", isOn = true) {}
            GFrameButton("phone", "Call") {}
            GFrameButton("video", "Video", isOn = true) {}
            GFramedSymbol("lock")
        }
        Line {
            GDiscButton("plus", "Add", {}, rim = G.colors.border)
            GDiscButton("xmark", "Remove", {}, size = 36.dp, ground = G.colors.track)
            GQuietButton("ellipsis", "More", {})
            Box(Modifier.background(GPalette.graphite900)) { GOverMediaButton("xmark", "Close") {} }
            GTextLink("Learn more", {})
        }
        Line {
            GComposerButton("plus", "Attach", 44.dp) {}
            GSendButton("arrow.up", "Send", 44.dp) {}
            GSendButton("arrow.up", "Send", 44.dp, lifted = true) {}
            GRecordDisc(false, "Record", 44.dp)
            GRecordDisc(true, "Stop", 44.dp)
            GWaitDisc("5", 44.dp)
        }
    }

    @Composable
    private fun ButtonRows() {
        Line {
            GButton("Save", {}, variant = GButtonVariant.Primary)
            GButton("Cancel", {})
            GButton("Later", {}, variant = GButtonVariant.Ghost)
            GButton("New", {}, icon = "plus")
        }
        Line {
            GButton("Delete", {}, variant = GButtonVariant.Danger)
            GButton("Leave", {}, destructive = true)
            GButton("Glass", {}, variant = GButtonVariant.Glass)
            GButton("Send", {}, variant = GButtonVariant.GlassProminent)
        }
        Line {
            GButton("Large", {}, compact = false)
            GButton("Disabled", {}, enabled = false)
            GButton({}, variant = GButtonVariant.Primary) { GIcon("star.fill"); Text("Own content") }
        }
        Line {
            GIconButton("trash", "Delete", {})
            GIconButton("pencil", "Edit", {}, glass = false)
            GIconButton("pencil", "Edit", {}, enabled = false)
        }
    }

    @Test fun pressed() = drawColumn("atoms-pressed") {
        val controls: List<Pair<String, @Composable () -> Unit>> = listOf(
            "Primary" to { GButton("Save", {}, variant = GButtonVariant.Primary) },
            "Secondary" to { GButton("Reset", {}) },
            "Ghost" to { GButton("Later", {}, variant = GButtonVariant.Ghost) },
            "Danger" to { GButton("Delete", {}, variant = GButtonVariant.Danger) },
            "Destructive" to { GButton("Leave", {}, destructive = true) },
            "Prominent" to { GButton("Send", {}, variant = GButtonVariant.GlassProminent) },
            "Chips" to { Line(4.dp) { GChip("On", true) {}; GChip("Off", false) {} } },
            "Icon" to { GIconButton("trash", "Delete", {}) },
            "Slider" to { GSlider(0.5f, {}, Modifier.width(120.dp)) },
        )
        controls.forEach { (name, control) ->
            Row(verticalAlignment = Alignment.CenterVertically) {
                Text(name, style = G.type.caption, color = G.colors.textDiscret, modifier = Modifier.width(90.dp))
                Box(Modifier.width(150.dp)) { control() }
                CompositionLocalProvider(LocalGPressedPreview provides true) { Box(Modifier.width(150.dp)) { control() } }
            }
        }
        Line { GSwitch(true); GSwitch(true, pressed = true); GSwitch(false); GSwitch(false, pressed = true) }
    }

    @Test fun inputs() = drawColumn("atoms-inputs", withContrast) {
        GTextField("Name", "Florian", {})
        GFieldFrame("", {}, prompt = "A field alone", icon = "at")
        Card {
            GToggleRow("Notifications", true, {}, detail = "A sentence that explains the setting.")
            GToggleRow("Off", false, {})
            GFormToggleRow("Public", true, {}, detail = "Anyone can find it.")
            GSlider(0.6f, {}, label = "Volume")
            GStepper("Reminders", 3, {}, 0..10)
            GTextField("Email", "florian@", {}, isError = true, footer = "Not an address.")
            GTextField("Note", "", {}, prompt = "A word for later", singleLine = false)
            Line {
                GCheckCircle(true)
                GCheckCircle(false)
                GInlineCheck(true, "Milk", "Done", 22.dp) {}
                GInlineCheck(false, "Bread", "To do", 22.dp) {}
                GChip("Unread", true) {}
                GChip("All", false) {}
            }
        }
        Line {
            GColorSwatch(G.colors.accent, true, "Rust", "Chosen") {}
            GColorSwatch(G.colors.info, false, "Blue", "Chosen") {}
            GColorDisc(false, "None", Modifier.size(44.dp), onClick = {}) { GNoneSymbol() }
            GRingedSwatch(G.colors.success, true, "Green") {}
            GRingedSwatch(G.colors.warning, false, "Yellow") {}
        }
    }

    @Test fun marks() = drawColumn("atoms-marks") {
        GPageTitle("Notifications", "What reaches you, and when.")
        Line(6.dp) { GBadge("Article", icon = "doc.text"); GTone.entries.forEach { GBadge(it.name, tone = it) } }
        Line {
            GTag("Admin", G.colors.selectedFill, G.colors.accentText, icon = "star")
            GDotChip("Team", G.colors.info)
            GDotChip("Small", G.colors.success, small = true)
            GUnreadBadge(3)
            GUnreadBadge(128)
            GMentionBadge()
        }
        Line {
            GDot(G.colors.success)
            GDot(G.colors.error, size = 14.dp, rim = G.colors.background)
            GDotLabel("In a call", G.colors.success)
            GPresence.entries.forEach { GPresenceDot(it, 14.dp, G.colors.background, it.name) }
        }
        Line {
            GSymbolDisc("bell", 44.dp)
            GNumberDisc("2")
            GDayDisc("14", true, 32.dp, G.type.callout)
            GDayDisc("15", false, 32.dp, G.type.callout)
            GIconTile("lock", G.colors.info)
            GIcon("star.fill", "Favourite", tint = G.colors.warning)
            GIcon("heart", size = 24f)
        }
        GDivider()
        GDivider(inset = 40.dp)
        GLabeledDivider("Today")
        GLabeledDivider("New messages", strong = true)
        Line { GColorBar(G.colors.accent, Modifier.height(32.dp)); GColorBar(G.colors.info, Modifier.height(32.dp)) }
        GDropPlace.entries.forEach { place -> Box(Modifier.fillMaxWidth().height(32.dp).gDropMark(place, G.colors.accent, GRadius.md)) }
    }

    @Test fun pictures() = drawColumn("atoms-pictures") {
        Line {
            GAvatar("F", G.colors.info, 48.dp)
            GPhotoDisc(null, 48.dp) { GPersonPlaceholder() }
            GPhotoDisc(null, 48.dp) { GInitialsPlaceholder("ML", 48.dp) }
            GAvatarPair(2, 48.dp) { GAvatar("$it", G.colors.success, 32.dp) }
            GPresenceBadge(GPresence.Online, "Online", 48.dp, G.colors.background) { GAvatar("L", G.colors.warning, 48.dp) }
            GStoryRing(true, size = 56.dp) { GAvatar("S", G.colors.accent, 48.dp) }
            GStoryRing(false, size = 56.dp) { GAvatar("S", G.colors.accent, 48.dp) }
        }
        Line {
            GEntityIcon(null, 48.dp, ground = gOwnColorBrush(G.colors.info)) { GInitials("SK", 48.dp) }
            Box(Modifier.gCutout(G.colors.error, 3.dp)) { GAvatar("C", G.colors.info, 40.dp) }
            Box(Modifier.gRing(G.colors.accent)) { GAvatar("R", G.colors.info, 40.dp) }
            Box(Modifier.size(56.dp).gPlaceholder())
            Box(Modifier.size(56.dp).background(G.colors.surface, CircleShape).gBubbleRim(CircleShape))
        }
        Line { GGradientWay.entries.forEach { Box(Modifier.size(64.dp).gGradientGround(G.colors.accent, G.colors.info, it)) } }
        Box(Modifier.width(240.dp).aspectRatio(1f).gStageFrame()) { GViewfinder(side = 200.dp) }
        Box(Modifier.fillMaxWidth().height(80.dp).clip(RoundedCornerShape(GRadius.md))) { Words("Under a veil"); GScrim {} }
    }

    @Test fun progress() = drawColumn("atoms-progress") {
        Line(16.dp) {
            GSpinner()
            GSpinner(progress = 0.6f)
            GProgressRing(0.4f, 44.dp) { Words("40") }
            GRollingNumber("1 284", G.type.title2, G.colors.textPrimary)
        }
        GProgressBar(0.4f)
        GSegmentedProgress(4, 1, 0.5f)
        GRangeBar(0.2f, 0.7f, listOf(G.colors.info, G.colors.warning), Modifier.fillMaxWidth())
        GWaveform(List(30) { (it * 37) % 100 }, 0.4f, G.colors.accent, G.colors.track, 40, Modifier.fillMaxWidth().height(36.dp))
        GWaveform(List(30) { (it * 37) % 100 / 100f }, 0.4f, G.colors.accent, G.colors.track, Modifier.fillMaxWidth().height(36.dp))
        GSkeleton(Modifier.width(260.dp))
        GSkeleton(height = 60.dp)
        GDial(0.7f, G.colors.accent, size = 180.dp) { Text("07:00", style = G.type.title, color = G.colors.textPrimary) }
    }
}
