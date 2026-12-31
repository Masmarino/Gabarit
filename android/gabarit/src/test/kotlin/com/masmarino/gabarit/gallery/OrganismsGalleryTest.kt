package com.masmarino.gabarit

import androidx.compose.animation.core.Animatable
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.unit.dp
import org.junit.Test

class OrganismsGalleryTest : Gallery() {
    @Test fun bars() = drawColumn("organisms-bars", listOf(Light, Dark, Accented, Ambience, Accessible)) {
        GTopBar("Messages", subtitle = "2 unread", statusBar = false, trailing = { GFrameButton("magnifyingglass", "Search") {} })
        GTopBar("Léa", subtitle = "online", back = {}, statusBar = false, floating = true, trailing = { GFrameButton("phone", "Call") {} })
        GPageBar("Settings", "Your account", onBack = {}, actions = { GBarButton("plus", "Add") {} })
        GPageBar("Floating", floating = true, onClose = {}, validation = GValidation {})
        GPageBand("bell", "Notifications", "What reaches you, and when.")
        GSheetBar(onClose = {}, validation = GValidation(enabled = false) {})
        GSheetLargeTitle("Community", "Its name, its roles, its channels.")
        GTabBar(listOf(GTab("today", "Today", "sun.max"), GTab("messages", "Messages", "bubble.left.and.bubble.right", 2),
            GTab("spaces", "Spaces", "square.grid.2x2", 120)), "messages", {})
    }

    @Test fun player() = drawColumn("organisms-player") {
        val words = GPlayerWords("Open the player", "Play", "Pause", "Previous", "Next")
        GMediaHeader("Night drive", detail = "Various artists · 2026", glow = G.colors.info, actions = {
            GButton("Play", {}, Modifier.weight(1f), GButtonVariant.Primary, icon = "play.fill")
            GButton("Shuffle", {}, Modifier.weight(1f), icon = "shuffle")
        }) { GCover(it, symbol = "square.stack") }
        GMiniPlayer("Low tide", "Harbour Lights", true, words, {}, {}, {}) { GCover(it) }
        Column(Modifier.fillMaxWidth().gMediaGround(listOf(G.colors.info, G.colors.accent, G.colors.success)).padding(16.dp)) {
            GScrubber(80f, {}, 0f..222f, "Position", "1:20 of 3:42")
            GPlayerControls(true, words, {}, {}, {}, start = { GMediaToggle("shuffle", "Shuffle", true, "On", {}) },
                end = { GMediaToggle("repeat.1", "Repeat", false, "Off", {}) })
            GMediaChip("moon.zzz", "Sleep timer", true, text = "14:59") {}
        }
    }

    @Test fun form() = draw("organisms-form", padding = 0.dp) {
        GLazyForm {
            gFormSection("Messages", "Muted conversations never ring.") {
                GToggleRow("Show previews", true, {}, contentPadding = GFormMetrics.rowPadding)
                GFormRow("Devices") { Words("3") }
            }
            gFormSectionRows("Members", "members", 3, { it }) { GFormRow("Member ${it + 1}") }
            gFormSection("With lines", separated = true) {
                GFormRow("One", divider = true)
                GFormRow("Two")
            }
            item {
                GFormSection("Rows") {
                    GRowButton("Invite people", {})
                    GRowButton("Leave the space", {}, destructive = true)
                }
                GFormSectionTitle("A title alone")
                GFormButtons { GButton("Reset", {}); GButton("Save", {}, variant = GButtonVariant.Primary) }
                GFormSection("Fields") { GRow { GTextField("Name", "Florian", {}) } }
            }
            gNavigationBarSpace()
            item { GNavigationBarSpacer() }
        }
    }

    @Test fun alert() = draw("organisms-alert") {
        GAlert("Delete the conversation?", {}, { GButton("Delete", {}, variant = GButtonVariant.Danger) }, message = "It cannot be undone.",
            dismiss = { GButton("Cancel", {}) })
    }

    @Test fun menus() = drawColumn("organisms-menus") {
        val items: List<@Composable () -> Unit> = listOf(
            { GMenuItem("Reply", "arrowshape.turn.up.left", {}) },
            { GMenuItem("Pinned", "pin", {}, checked = true) },
            { GMenuItem("Delete", "trash", {}, destructive = true) },
        )
        Box(Modifier.width(260.dp)) { GMenu(items) }
        GAttachMenu(listOf(GAttachItem("photo", "Photo") {}, GAttachItem("doc", "File") {}, GAttachItem("location", "Place") {}), "Close", {})
        GAttachButton("Attach", 44.dp) {}
        Box {
            Words("The menu's anchor")
            GDropdownMenu(true, {}) { items.forEach { it() } }
        }
    }

    @Test fun rows() = drawColumn("organisms-rows") {
        listOf("closed" to false, "open" to true).forEach { (name, open) ->
            GSwipeRow(name, open, {}, {}, leading = { GSwipeAction("Read", "envelope", G.colors.info) {} },
                trailing = { GSwipeAction("Delete", "trash", G.colors.error) {} }) { Box(Modifier.fillMaxWidth().padding(16.dp)) { Words("Swipe me: $name") } }
        }
        GReplySwipe(false, remember { Animatable(0f) }, { "10:42" }, {}) { Words("A message to answer") }
        GReorderableColumn(listOf("First", "Second", "Third"), { it }, { "Up $it" }, { "Down $it" }, {}, { GFormRow(it) }) {}
        GCallBar("Club alpin", "3 people", true, "Open", {}, true, "Microphone", {}, "Leave", {}) { GAvatar("C", G.colors.info, 32.dp) }
        GPhotoStack(3, 0, {}, { it }, "Open", "Next", "Previous", {}, {}, Modifier.size(200.dp)) { index, modifier ->
            Box(modifier.fillMaxSize().background(listOf(G.colors.info, G.colors.success, G.colors.warning)[index], RoundedCornerShape(GRadius.md)))
        }
    }

    @Test fun weather() = drawColumn("organisms-weather", listOf(Light, Dark, Accessible)) {
        val (cloud, rain, night) = listOf("cloud.fill", "cloud.rain.fill", "moon.stars.fill")
        Box {
            GSkyGround(rain, Modifier.height(200.dp))
            GWeatherHeader("13°", rain, listOf("Raining.", "Clearing around 8."), labels = listOf(GWeatherLabel("thermometer.medium", "Feels like 9°"), GWeatherLabel("wind", "14 km/h")))
        }
        GDayForecast(listOf(GDayMoment("Afternoon", "11°", cloud, listOf(cloud, cloud, rain)), GDayMoment("Evening", "9°", rain, listOf(rain, cloud, night)),
            GDayMoment("Tonight", "2°", night, listOf(night, night)), GDayMoment("Tomorrow", "4°", "sun.max.fill", listOf("cloud.sun.fill", "sun.max.fill"))), 0, {},
            "Rain from 4", listOf(GForecastHour("Now", cloud, "11°", current = true), GForecastHour("15 h", cloud, "11°", 0.3f, "30 %"), GForecastHour("16 h", rain, "10°", 0.75f, "75 %")))
        GForecastRow("Thursday", "31 Dec", "sun.max.fill", "Sunny", "8°", "-7°", {}, sky = listOf("sun.max.fill", "sun.max.fill", night))
        GForecastRow("Friday", "1 Jan", rain, "Rain, 8 mm", "13°", "7°", {}, sky = listOf(cloud, rain, "cloud.snow.fill", "cloud.bolt.rain.fill"), rain = "90 %")
        GWeatherFigures(listOf(GWeatherFigure("Wind", "14 km/h", "Gusts at 43", GWeatherGauge.Wind(45f)),
            GWeatherFigure("Sun", "08:44 – 17:02", "3 h left", GWeatherGauge.Daylight(0.36f, 0.71f, 0.58f)), GWeatherFigure("Humidity", "72 %", "Pleasant", GWeatherGauge.Water(0.72f)),
            GWeatherFigure("UV", "1", "Low", GWeatherGauge.Harm(0.09f)), GWeatherFigure("Visibility", "18 km", "Clear", GWeatherGauge.Level(0.9f))), 2)
        GWeatherSymbol("cloud.bolt.rain.fill", "Storm", size = 40.dp)
        GSkyRibbon(listOf(night, cloud, rain, "sun.max.fill"), 9.dp)
    }

    @Test fun toast() = draw("organisms-toast") {
        val toasts = rememberGToastState()
        remember { toasts.show("Link copied", "link"); 0 }
        GToastHost(toasts, Modifier.fillMaxSize()) { Words("The page under it") }
    }

    @Test fun assistant() = draw("organisms-assistant") {
        Column(verticalArrangement = Arrangement.spacedBy(16.dp)) {
            Line(20.dp) {
                GFloatingBubble(G.colors.accent) { GIcon("sparkles") }
                GFloatingBubble(G.colors.info, waiting = true) { GIcon("sparkles") }
                GSmokeBurst(GSmokePeak, 80.dp)
            }
            GDropletBubble("Shall I add it to your day?", G.colors.info) {}
            GAssistantPanel(G.colors.accent, Modifier.fillMaxWidth().height(180.dp)) { Box(Modifier.padding(16.dp)) { Words("What can I do?") } }
        }
        GSpeechBubble("Hello", { Offset(300f, 1200f) }, 116f)
        GDropDisc(true, false, Offset(400f, 1500f), "Put aside")
    }

    @Test fun spotlight() = draw("organisms-spotlight") {
        val actions = listOf(GSpotlightAction("Reply", "arrowshape.turn.up.left") {},
            GSpotlightAction("Edit", "pencil", detail = "14:32") {}, GSpotlightAction("Delete", "trash", destructive = true) {})
        GMessageSpotlight(Rect(32f, 500f, 500f, 620f), false, actions, "Close", {}, remember { GSpotlightState() }, barWidth = 200.dp,
            bar = { modifier -> Box(modifier.size(200.dp, 56.dp).background(G.colors.surface)) }) {
            Box(Modifier.gBubbleGround(gBubbleShape(mine = false, last = true), null).padding(12.dp)) { Words("The lifted message") }
        }
    }

    @Test fun drawer() = draw("organisms-drawer", padding = 0.dp) {
        GSideDrawer(true, {}, drawer = { Box(Modifier.padding(20.dp)) { Words("The drawer") } }) {
            Box(Modifier.fillMaxSize(), Alignment.Center) { Words("The page") }
        }
    }
}
