package com.masmarino.gabarit

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import org.junit.Test

class LayoutsGalleryTest : Gallery() {
    @Test fun headers() = drawColumn("layouts-headers") {
        GLargeTitleBar("Messages", "2 unread", actions = { GBarButton("plus", "New") {} })
        GLargeTitleBar("Notes", onBack = {})
        GFloatingHeader({}, leading = { Words("Marie") }) { GBarButton("phone", "Call") {} }
        GPageHeader("Account", "Your name and your photo", onBack = {})
        GSheetHeader("Community", "Its name, its roles.", onClose = {}, validation = GValidation(refusal = "The name is taken.") {})
        Box(Modifier.fillMaxWidth().height(80.dp).gGlassPanel(), Alignment.Center) { Words("A panel") }
    }

    @Test fun columns() = draw("layouts-columns") {
        GTwoColumns({ item { Card { Words("The first column") } } }, { item { Card { Words("The second column") } } }, Modifier.fillMaxSize())
    }

    @Test fun pagedSheet() = draw("layouts-paged-sheet") { GPagedSheet(true, {}, fitted = true) { SheetContent() } }

    @Test fun fullSheet() = draw("layouts-full-sheet") { GFullSheet(true, {}) { SheetContent() } }

    @Test fun fullScreen() = draw("layouts-full-screen") { GFullScreen({}) { SheetContent() } }

    @Test fun navigation() = draw("layouts-navigation") { GNavigationStack(listOf("First", "Second"), {}) { page -> SheetContent(page ?: "Root") } }

    @Composable
    private fun SheetContent(title: String = "The page") = GTitledPage(Modifier.fillMaxSize()) {
        GLazyForm {
            item { GFoldingTitle(title) { GSheetLargeTitle(title) } }
            gFormSection("Section") { GFormRow("One"); GFormRow("Two") }
        }
    }
}
