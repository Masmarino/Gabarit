package com.masmarino.gabarit

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import org.junit.Test

/** One test for every modal sheet: under Robolectric, Compose shows them only in the first test of a process. */
class ModalSheetsGalleryTest : Gallery() {
    @Test fun modalSheets() {
        sheet()
        bottomSheet()
        contentSheet()
    }

    private fun sheet() = draw("organisms-sheet") {
        GSheet("Reminder", {}, "On all your devices") {
            Column(Modifier.padding(horizontal = 20.dp), Arrangement.spacedBy(18.dp)) {
                GTextField("Title", "Buy a present for Léa", {})
                GPicker("Repeat", listOf("Once", "Every day"), "Once", { it }, {}, style = GPickerStyle.Chips)
                GFormSection("Due") {
                    GToggleRow("Date", false, {}, contentPadding = GFormMetrics.rowPadding)
                    GToggleRow("Important", true, {}, contentPadding = GFormMetrics.rowPadding)
                }
                GFormButtons { GButton("Delete", {}, destructive = true); GButton("Save", {}, variant = GButtonVariant.Primary) }
            }
        }
    }

    private fun bottomSheet() = draw("organisms-bottom-sheet") {
        GBottomSheet({}, handle = true) { Column(Modifier.padding(20.dp)) { Words("What the sheet holds"); GFormSection("Section") { GFormRow("Row") } } }
    }

    private fun contentSheet() = draw("layouts-content-sheet") {
        GContentSheet({}) {
            GSheetHeader("Community", onClose = {})
            Column(Modifier.padding(20.dp), Arrangement.spacedBy(12.dp)) { GFormSection("Settings") { GFormRow("Roles"); GFormRow("Channels") } }
        }
    }
}
