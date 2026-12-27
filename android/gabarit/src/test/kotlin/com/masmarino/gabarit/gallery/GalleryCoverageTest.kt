package com.masmarino.gabarit

import java.io.File
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class GalleryCoverageTest {
    @Test fun everyPublicComponentIsInTheGallery() {
        val components = kotlinFiles("src/main").flatMap { file -> component.findAll(file.readText()).map { it.groupValues[1] } }.toSet()
        val gallery = kotlinFiles("src/test").filter { it.name == "Gallery.kt" || it.name.endsWith("GalleryTest.kt") }.joinToString("\n") { it.readText() }
        assertTrue("only ${components.size} components found", components.size > 200)
        assertEquals(emptyList<String>(), components.filterNot { Regex("""\b$it\b""").containsMatchIn(gallery) }.sorted())
    }

    private fun kotlinFiles(folder: String) = File(folder).walk().filter { it.extension == "kt" }.toList()

    private companion object {
        val component = Regex("""@Composable\s+(?:@\w+(?:\([^)]*\))?\s+)*fun\s+(?:<[^>]+>\s+)?(?:\w+\.)?(G\w+)""")
    }
}
