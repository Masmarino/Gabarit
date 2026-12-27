package com.masmarino.gabarit

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.pager.rememberPagerState
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import org.junit.Test

class PagesGalleryTest : Gallery() {
    @Test fun reading() = draw("pages-reading", padding = 0.dp) {
        GReadingPage("Privacy", {}, subtitle = "Updated today") { items(4) { Card { Words("Paragraph ${it + 1}") } } }
    }

    @Test fun sheetPage() = draw("pages-sheet", padding = 0.dp) {
        GSheetPage("Community", "Its name, its roles, its channels.", onBack = {}, validation = GValidation {}) {
            gFormSection("Settings") { GFormRow("Roles"); GFormRow("Channels") }
        }
    }

    @Test fun introduction() = draw("pages-introduction", padding = 0.dp) {
        Column(Modifier.fillMaxSize()) {
            GIntroduction(rememberPagerState { 3 }, "Page 1 of 3", brand = { Words("SkollN") }, skip = { GTextLink("Skip", {}) },
                buttons = { GSheetButton("Continue", {}) }) {
                GIntroductionPage("Yours alone", "Only you and your contacts read your messages.", listOf("lock" to "Encrypted", "iphone" to "On your phone")) {
                    GSymbolDisc("lock", 96.dp)
                }
            }
        }
    }
}
