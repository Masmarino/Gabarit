package com.masmarino.gabarit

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
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.input.TextFieldValue
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import org.junit.Test

class MoleculesGalleryTest : Gallery() {
    @Test fun formRows() = drawColumn("molecules-form-rows", gap = 0.dp) {
        GFormRow("Profile", detail = "Name, photo, pronouns", icon = "person.crop.circle", onClick = {}) { GIcon("chevron.right", size = 13f) }
        GFormRow("Devices", icon = "macbook.and.iphone") { Words("3") }
        GFormRow("Sign out", icon = "rectangle.portrait.and.arrow.right", destructive = true, onClick = {})
        CompositionLocalProvider(LocalGRowDividers provides true) { GFormRow("With its line", divider = true) }
        GMenuRow("Roles", "person.badge.shield.checkmark", GPalette.indigo600, value = "4") {}
        GMenuRow("Notifications", "bell", GPalette.red600, value = "Off", warns = true) {}
        GMenuRow("Newest first", true, {})
        GChoiceRow("System", true, {})
        GChoiceRow("Dark", false, {})
        GRow { GValueRow("Devices", "3") }
        GRowButton("Invite people", {})
        GRowButton("Leave the space", {}, destructive = true)
        GCheckRow("Bring the tent", true, G.colors.info) {}
        GCheckRow("Bring the stove", false, G.colors.info) {}
        GTryRow("Chime", true, "play", "Listen", onSelect = {}, onTry = {})
        GIdea("Plan the weekend", "sparkles") {}
        GProfileHeader("Florian", "Online", {}) { GAvatar("F", G.colors.info, 56.dp) }
        GEmptyLine("Nothing here yet.", "tray")
        GNumberedLine("1", "Open the settings.")
    }

    @Test fun records() = drawColumn("molecules-records", gap = 4.dp) {
        GGroupTitle("Recently played")
        Line(12.dp) {
            GCoverTile("Night drive", 140.dp, detail = "Various artists", onClick = {}) { GCover(it, symbol = "square.stack") }
            GCoverTile("Picked for you this week", 180.dp, detail = "Playlist", large = true, onClick = {}) { GCover(it, symbol = "music.note.list") }
        }
        GCoverRow("Harbour Lights", detail = "Playlist", onClick = {}) { GCover(it, round = true, symbol = "music.mic") }
        Box { GMediaRow("Low tide", detail = "Harbour Lights", duration = "3:42", onClick = {}) { GCover(it) }; GRankDisc(1) }
        GMediaRow("Slow ferry", detail = "Harbour Lights", duration = "4:05", playing = "Playing", onClick = {}) { GCover(it) }
        GMediaRow("Breakwater", number = 3, duration = "2:58", onClick = {})
    }

    @Test fun choices() = drawColumn("molecules-choices") {
        GPicker("Appearance", listOf("System", "Light"), "Light", { it }, {})
        GPicker("Size", listOf("Small", "Medium", "Large"), "Medium", { it }, {}, style = GPickerStyle.Chips)
        GPicker("Who sees when I am online, and when I was", listOf("My contacts", "Nobody"), "Nobody", { it }, {}, style = GPickerStyle.Chips)
        GSegmentedControl(listOf("Day", "Week", "Month"), "Week", { it }, {})
        Card { GSegmentedControl(listOf("Day", "Week", "Month"), "Day", { it }, {}) }
        GScrollingTabs(listOf("All", "Photos", "Links", "Files"), "Photos", {})
        GUnderlineTabs(listOf("Chats", "Calls"), 0) {}
        Line {
            GCaptioned("Rust", true) { GRingedSwatch(G.colors.accent, true, "Rust") {} }
            GCaptioned("Blue", false, note = "Soon") { GRingedSwatch(G.colors.info, false, "Blue") {} }
            GIconChoice("house", "House", true, G.colors.accent) {}
            GIconChoice("star", "Star", false, G.colors.accent) {}
        }
        Line {
            GSelectableTile("Tile", true, Modifier.width(80.dp), onClick = {}) { GNoneTile() }
            GSelectableTile("Locked", false, Modifier.width(80.dp), onClick = {}) { GLockedVeil(Modifier.fillMaxSize()) }
            GSelectableLabel("Label", true) {}
            GSelectableLabel("Label", false) {}
            GSelectableSwatch("Swatch", true, Modifier.background(G.colors.info), onClick = {})
        }
        GColorMixer("Your colour", G.colors.info, "Hue", "Saturation", "Brightness") {}
    }

    @Test fun fields() = drawColumn("molecules-fields") {
        GSearchField("", {}, prompt = "Search")
        GSearchField("Marie", {}, prompt = "Search")
        GSearchField(TextFieldValue("Léa"), {}, prompt = "Search")
        Card { GSearchField("", {}, prompt = "Search", glass = false) }
        GSearchLink("Search the messages") {}
        GSearchLink("Search, floating", floating = true) {}
        GGlassField("link", "Paste a link", "", {})
        GComposerField(TextFieldState(), "Message", 44.dp, Modifier.fillMaxWidth())
        GComposerField(TextFieldState("On my way"), "Message", 44.dp, Modifier.fillMaxWidth())
        Box(Modifier.background(GPalette.graphite900).padding(8.dp)) { GOverMediaField("Reply", "", {}, "Reply to the story") {} }
        GToolbar {
            GToolButton("Bold", letter = "B", on = true) {}
            GToolButton("Italic", letter = "I") {}
            GToolButton("List", icon = "list.bullet") {}
        }
        Line { GRemovableChip("Marie", "Remove") {}; GTagChip("SK", "SkollN", "Open", {}, 24.dp, 14.dp, 12.sp) }
        GActionStrip("2 selected") { GTextLink("Delete", {}) }
        GSuggestionList("Mentions", listOf("Marie", "Hugo"), { it }, {}) { GSuggestionLabel(it, "Member") }
    }

    @Test fun conversations() = drawColumn("molecules-conversations", gap = 10.dp) {
        GConversationRow(true, false, {}, leading = { GAvatar("M", G.colors.info, 44.dp) }) { Words("Marie"); Words("With pleasure") }
        GConversationRow(false, true, {}, onGlass = true, leading = { GAvatar("H", G.colors.success, 44.dp) }) { Words("Hugo") }
        GColumnRow("Notes", true, false, {}, icon = "note.text", detail = "12")
        GColumnRow("Groceries", false, true, {}, icon = "cart")
        GGlassRow("general", "number", true, false, {})
        GGlassRow("hikes", "number", false, true, {})
        GGlassRow("archive", "number", false, false, {}, quiet = true)
        Line {
            GPinnedTile("Léa", true, {}) { GAvatar("L", G.colors.warning, 56.dp) }
            GPinnedTile("Club", false, {}, quietTitle = "Muted") { GAvatar("C", G.colors.info, 56.dp) }
        }
        GSidebarLine("Inbox", "tray", true, count = 3) {}
        GSidebarLine("Projects", "folder", false, level = 1) {}
        Line {
            GRailTile(true, count = 3) { Words("A") }
            GRailTile(false, quiet = true) { Words("B") }
            GRailTile(false, mention = true, live = true, glow = G.colors.info) { Words("C") }
            GRailMark("Home", true, onClick = {}) { GIcon("house") }
            GRailButton("plus", "Add") {}
        }
        Line {
            GRailTab("Messages", "bubble.left", true, count = 2) {}
            GRailTab("Calls", "phone", false) {}
            GDockTile("Notes", true, onClick = {}) { GIcon("note.text") }
            GFolderPreview(4, G.colors.info, Modifier.size(56.dp)) { _, size, radius ->
                Box(Modifier.size(size).background(G.colors.accent, RoundedCornerShape(radius)))
            }
        }
    }

    @Test fun messages() = drawColumn("molecules-messages", gap = 10.dp) {
        val shape = gBubbleShape(mine = false, last = true)
        Box(Modifier.gBubbleGround(shape, null).padding(12.dp)) { Words("Shall we meet at ten?") }
        Box(Modifier.gBubbleGround(gBubbleShape(mine = true, last = true), G.colors.accent).padding(12.dp)) { Words("Yes, see you there") }
        Box(Modifier.background(G.colors.info, shape).size(80.dp, 48.dp))
        GMessageQuote("Marie", GInlineText(AnnotatedString("The quoted words")), "Marie said", onInk = false)
        GReplyBar("arrowshape.turn.up.left", "Reply to Marie", GInlineText(AnnotatedString("The quoted words")), "Cancel", {})
        GThumbnailQuote("Story", "Yesterday") { Box(Modifier.size(36.dp).background(G.colors.info)) }
        GTypingBubble("Marie is writing") { GAvatar("M", G.colors.info, 28.dp) }
        Box(Modifier.size(80.dp, 44.dp)) { GReactionBubble(mine = false, tailStart = true, index = 0) { Words("+1") } }
        Box(Modifier.gFloatingSurface(CircleShape).padding(6.dp)) {
            Line { GReactionButton("Heart", {}, selected = true) { GIcon("heart") }; GReactionMoreButton("More", false) {} }
        }
        Line {
            GPlayDisc(false, false, {}, 40.dp, 18.dp, G.colors.accent, Color.White, "Play")
            GPlayDisc(true, true, {}, 40.dp, 18.dp, G.colors.accent, Color.White, "Pause", progress = 0.4f)
            GSpeedChip("1.5x", G.colors.textPrimary) {}
        }
        GRecordingBar(true, false, "Play", "0:12", List(24) { (it * 31) % 100 }, 44.dp, Modifier.fillMaxWidth()) {}
        GFileRow("Report.pdf", "2.4 MB", "doc.text")
        GFileRow("Photos.zip", "Sending", "doc", sending = 0.4f)
    }

    @Test fun answers() = drawColumn("molecules-answers", gap = 10.dp) {
        GAttachmentRow("Invoice.pdf", "120 KB", "doc.text", {}, trailing = "Open")
        GViewOnceRow("Photo", "View once", "eye", opened = false, color = G.colors.accent)
        GChatQuestion("What is on tomorrow?")
        GChatAnswer { GChatListItem("1.") { Words("Dentist at ten") }; GChatQuote { Words("Bring the letter") } }
        GCodeBlock("let total = 3", "swift", "Copy") {}
    }

    @Test fun cards() = drawColumn("molecules-cards", gap = 10.dp) {
        GCardRow({}) { GIcon("star"); Words("A row on its card") }
        GCardRow({}, plain = true, tint = G.colors.info) { Words("Plain, tinted") }
        GTitledGlass("Today", "See all", {}, detail = "3 events") { Words("Dentist") }
        GDocumentCard("Minutes", "Yesterday", "doc.text", {}, mark = "pin", markDescription = "Pinned")
        GSummaryRow("Storage", "2 GB used", "externaldrive", {})
        GPromptRow("Back up", "Keep your messages", "icloud", "Start") {}
        GAskBanner("Turn on notifications?", "bell", "Turn on", {}, "Close", {})
        GTextBlock("A block of text on its own ground.", G.colors.track, icon = "info.circle")
        Line {
            GActionTile("Photo", "Send a photo", onClick = {}) { GIcon("photo") }
            Box(Modifier.size(72.dp).gCard())
            Box(Modifier.size(72.dp).gCardDepth(CircleShape))
            Box(Modifier.size(72.dp).gGlassCard())
            Box(Modifier.size(72.dp).gGlassCard(tint = G.colors.info.copy(alpha = 0.2f)))
        }
        CompositionLocalProvider(LocalGRowDividers provides true) { Box(Modifier.fillMaxWidth().height(44.dp).gRowDivider()) }
    }

    @Test fun moreCards() = drawColumn("molecules-cards-more", gap = 10.dp) {
        GBannerHeader("Club alpin", "12 online", detail = "Hikes", icon = { GAvatar("C", G.colors.info, 44.dp) }) {
            Box(Modifier.fillMaxSize().background(G.colors.info))
        }
        GFootedPanel(foot = { GTextLink("Open", {}) }) { Words("A panel and its foot") }
        GFloatingCard("Incoming call", "Marie", "phone", G.colors.success) { GButton("Answer", {}) }
        GNoteCard("Groceries", "Milk, bread, apples", listOf("Home"), "Today", {}, {})
        GNoteCard("Trip", "Tickets and tent", emptyList(), "Yesterday", {}, {}, tint = G.colors.warning, selected = true)
        GLinkCard("Snowshoes", "A weekend in the Vercors", "example.org") {}
        GTable {
            Line(0.dp) { GTableCell(true, "Name", {}) { Words("Name") }; GTableCell(true, "Age", {}) { Words("Age") } }
            Line(0.dp) { GTableCell(false, "Léa", {}) { Words("Léa") }; GTableCell(false, "31", {}) { Words("31") } }
        }
        GTileGrid(listOf("A", "B", "C"), 100.dp) { Box(Modifier.height(40.dp).gCard(), Alignment.Center) { Words(it) } }
        GCardGrid(listOf("A", "B"), 2) { Box(Modifier.fillMaxWidth().height(40.dp).gCard(), Alignment.Center) { Words(it) } }
        GMenuCard("Actions", menu = { GMenuItem("Open", "eye", {}) }) { Words("A card with a menu") }
    }

    @Test fun notices() = drawColumn("molecules-notices", gap = 10.dp) {
        GNoticeCard("Your key has changed.") { GTextLink("Verify", {}) }
        GInviteCard {
            GInviteTitle("Join the space", "person.2", closeTitle = "Close", onClose = {})
            GActionLine("Copy the link", "link") {}
            GStatusLine("Valid for 7 days", "clock")
        }
        GOfferCard("SkollN+", "Support the app", "star", G.colors.warning, "See") {}
        GOfferRow("A new release is ready", "sparkles", G.colors.info) {}
        GUnsavedBar("Unsaved changes", "Reset", "Save", {}, {})
        GUnsavedBar("Saving", "Reset", "Save", {}, {}, busy = true)
        GSuggestion("Dentist", "Tomorrow at 10:00", "calendar", false, {}, "Dismiss", {}, warning = "Another event is at 10:00")
        GSuggestion("Dentist", "Added", "calendar", true, {}, "Dismiss", {}, undoTitle = "Undo")
        Box(Modifier.fillMaxWidth().height(60.dp)) { GFloatingPill("New messages", "arrow.down", true) {} }
        Box(Modifier.fillMaxWidth().height(60.dp)) { GFloatingPill("New messages", "arrow.down", true, compact = true, compactTitle = "Latest message") {} }
    }

    @Test fun empty() = drawColumn("molecules-empty") {
        Box(Modifier.height(280.dp)) {
            GEmptyState("tray", "No messages yet", "Start a conversation.", actionTitle = "New", actionIcon = "square.and.pencil", action = {})
        }
        GEmptySection("calendar", G.colors.info, "No events", "Your day is free.", action = {})
        GEmptyList("magnifyingglass", "Nothing found", "Try another word.", Modifier.height(180.dp))
        GEmptyPane("bubble.left", "Choose a conversation", Modifier.height(100.dp))
    }

    @Test fun gates() = drawColumn("molecules-gates") {
        GIntroCard("Notes", "Write, and find it on every device.") { GIcon("note.text", size = 40f) }
        GWarningGate("exclamationmark.triangle", "Leave?", "The history goes with it.") { GSheetButton("Leave", {}, destructive = true) }
        Box(Modifier.height(320.dp)) { GExplanationPage("lock", "Encrypted", "Only you can read it.") { GSheetButton("Continue", {}) } }
    }

    @Test fun calendar() = drawColumn("molecules-calendar", gap = 10.dp) {
        GAgendaRow("Dentist", "Rue des Lilas", "10:30", G.colors.info, onClick = {})
        GAgendaRow("Team call", "Online", "13:00", G.colors.accent, now = true)
        GAgendaHighlight("Dentist", "Rue des Lilas", "10:30", G.colors.info)
        GEventBlock("Dentist", G.colors.info, "Dentist at 10:30", Modifier.fillMaxWidth().height(48.dp), time = "10:30") {}
        GEventBlock("Opaque", G.colors.success, "Opaque", Modifier.fillMaxWidth().height(48.dp), opaque = true) {}
        GEventStrip("Holidays", G.colors.warning, Modifier.fillMaxWidth()) {}
        GEventLine("Dinner", "20:00", G.colors.accent, place = "Marie's") {}
        GNowLine(true, Modifier.fillMaxWidth())
        Line { GDayHeading("Mon", "14", true) {}; GDayHeading("Tue", "15", false) {}; GDayPick("W", "16", true) {}; GDayPick("T", "17", false) {} }
    }

    @Test fun charts() = drawColumn("molecules-charts") {
        val values = listOf(4f, 7f, 5f, 9f, 6f, 8f)
        val measures = values.map(Float::toDouble)
        val frame = Modifier.fillMaxWidth().height(110.dp)
        GAreaChart(values, 4f, 5f, G.colors.warning, G.colors.info, frame)
        GBarChart(listOf(10, 40, 25, 60), G.colors.info, frame)
        GMeasureChart(measures, 0.0..10.0, G.colors.accent, 2, {}, frame, second = List(6) { 3.0 })
        GMeasureChart(measures, 0.0..10.0, G.colors.accent, null, {}, frame, bars = true, now = 0.5f)
        GDetailCard { GDetailHeading("Wind", "wind"); Words("12 km/h") }
        GMetricCard("Humidity", "humidity", "64 %", "Dew point 9°", Modifier.width(180.dp))
    }

    @Test fun calls() = drawColumn("molecules-calls", listOf(Light, Dark, Ambience), gap = 10.dp) {
        GCallLine("Marie", "Yesterday, 12 min", "phone.arrow.up.right")
        GCallLine("Hugo", "Missed", "phone.down", missed = true)
        GJoinButton("Join", "phone") {}
        GCallNotice("Marie is reconnecting")
        GCallBanner("The network is weak", "wifi", GPalette.amber600, "Close", {})
        OnStage()
        GCallPanel("Sound") { GCallOption("Noise reduction", "For a noisy room", "waveform", true) {} }
    }

    @Composable
    private fun OnStage() = Column(Modifier.background(GPalette.graphite950).padding(10.dp), Arrangement.spacedBy(10.dp)) {
        Line {
            GCallButton("phone.down", "Hang up", G.colors.error) {}
            GCallToggle("mic", "Microphone", true) {}
            GCallToggle("video", "Camera", false) {}
            GBarToggle("mic", "Microphone", true) {}
        }
        Line {
            GCallDisc("mic", "Microphone", true) {}
            GCallDisc("phone.down", "Leave", false, danger = true) {}
            GCallChip("Speaker", "speaker.wave.2", true) {}
            GCallChip("Phone", "iphone", false) {}
        }
        GCallCapsule("Leave", "phone.down", G.colors.error) {}
        GCallWideButton("Answer", "phone", G.colors.success) {}
        GCallTile(true, Modifier.width(140.dp)) { GCallTag(Modifier.align(Alignment.BottomStart)) { GIcon("mic.slash", size = 12f); Words("Marie") } }
    }

    @Test fun media() = drawColumn("molecules-media") {
        Box(Modifier.size(200.dp, 130.dp).background(G.colors.info, RoundedCornerShape(GRadius.md))) {
            GMediaRim(GRadius.md)
            GMediaPlay(48.dp, 22.dp, Modifier.align(Alignment.Center))
            GMediaLabel("0:32", Modifier.align(Alignment.BottomEnd).padding(6.dp), icon = "video")
            GMediaProgress(0.4f, Modifier.align(Alignment.TopEnd).padding(6.dp))
        }
        GMediaTile(1.5f, "Open", Modifier.width(200.dp), onClick = {}) { Box(Modifier.fillMaxSize().background(G.colors.success)) }
        GOverMediaCapsule("Reply", icon = "arrowshape.turn.up.left", onClick = {})
        Box(Modifier.background(Color.Black).padding(vertical = 12.dp)) {
            GThumbnailStrip(5, 1, { "Photo $it of 5" }, {}) { Box(Modifier.fillMaxSize().background(G.colors.success)) }
        }
    }
}
