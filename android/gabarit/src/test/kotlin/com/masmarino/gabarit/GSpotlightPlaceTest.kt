package com.masmarino.gabarit

import org.junit.Assert.assertEquals
import org.junit.Test

/** Where a lifted message, its bar and its menu go: never off the screen, whatever their size. */
class GSpotlightPlaceTest {
    @Test
    fun aBarWiderThanTheScreenStaysAtTheMargin() {
        assertEquals(12f, gSpotlightLeft(x = 200f, width = 348f, screen = 308f, margin = 12f), 0f)
        assertEquals(12f, gSpotlightLeft(x = -40f, width = 348f, screen = 308f, margin = 12f), 0f)
    }

    @Test
    fun aBarThatFitsFollowsTheMessage() {
        assertEquals(50f, gSpotlightLeft(x = 50f, width = 250f, screen = 411f, margin = 12f), 0f)
        assertEquals(149f, gSpotlightLeft(x = 300f, width = 250f, screen = 411f, margin = 12f), 0f)
        assertEquals(12f, gSpotlightLeft(x = 0f, width = 250f, screen = 411f, margin = 12f), 0f)
    }

    // A phone 800 high: safe from 40 to 760; a bar of 56, a gap of 10, a menu of 7 times 48.
    private fun place(messageTop: Float, message: Float, panelOpen: Boolean = false, zoneBottom: Float = 760f) =
        gSpotlightPlace(zoneTop = 40f, zoneBottom = zoneBottom, bar = 56f, gap = 10f, menu = 336f, messageTop = messageTop,
            message = message, panelOpen = panelOpen, keep = 88f)

    @Test
    fun aShortMessageStaysInItsPlace() {
        val p = place(messageTop = 300f, message = 44f)
        assertEquals(false, p.cut)
        assertEquals(44f, p.messageHeight, 0f)
        assertEquals(336f, p.menuHeight, 0f)
        assertEquals(300f - 56f - 10f, p.top, 0f)
        // Too low for the menu to fit under it: raised just enough.
        assertEquals(760f - (56f + 10f + 44f + 10f + 336f), place(messageTop = 500f, message = 44f).top, 0f)
    }

    @Test
    fun aLongMessageKeepsTheBarAndTheMenuInTheZone() {
        val p = place(messageTop = -1700f, message = 2400f)
        assertEquals(true, p.cut)
        assertEquals(40f, p.top, 0f)
        assertEquals(760f, p.top + 56f + 10f + p.messageHeight + 10f + p.menuHeight, 0.01f)
        assertEquals(336f, p.menuHeight, 0f)
    }

    @Test
    fun theOpenPanelGivesTheMenusRoomToTheMessage() {
        val p = place(messageTop = -1700f, message = 2400f, panelOpen = true, zoneBottom = 400f)
        assertEquals(true, p.cut)
        assertEquals(400f - 40f - 56f - 10f, p.messageHeight, 0.01f)
    }

    @Test
    fun aScreenOnItsSideScrollsTheMenuAndKeepsSomeOfTheMessage() {
        val p = place(messageTop = -1700f, message = 2400f, zoneBottom = 400f)
        assertEquals(88f, p.messageHeight, 0.01f)
        assertEquals(360f - 56f - 20f - 88f, p.menuHeight, 0.01f)
        assertEquals(400f, p.top + 56f + 10f + p.messageHeight + 10f + p.menuHeight, 0.01f)
    }
}
