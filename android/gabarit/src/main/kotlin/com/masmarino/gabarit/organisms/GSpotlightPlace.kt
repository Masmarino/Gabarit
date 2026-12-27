package com.masmarino.gabarit

import androidx.compose.runtime.Immutable

@Immutable
internal class GSpotlightPlace(val top: Float, val messageHeight: Float, val cut: Boolean, val menuHeight: Float)

internal fun gSpotlightPlace(zoneTop: Float, zoneBottom: Float, bar: Float, gap: Float, menu: Float, messageTop: Float, message: Float, panelOpen: Boolean, keep: Float): GSpotlightPlace {
    val room = (zoneBottom - zoneTop).coerceAtLeast(0f)
    val kept = message.coerceAtMost(keep)
    val menuHeight = menu.coerceAtMost((room - bar - 2 * gap - kept).coerceAtLeast(0f))
    val under = if (panelOpen) 0f else menuHeight
    val below = if (under > 0f) gap + under else 0f
    val limit = (room - bar - gap - below).coerceAtLeast(kept)
    val cut = message > limit
    val height = if (cut) limit else message
    val total = bar + gap + height + below
    val top = (messageTop - bar - gap).coerceAtLeast(zoneTop).coerceAtMost((zoneBottom - total).coerceAtLeast(zoneTop))
    return GSpotlightPlace(top, height, cut, menuHeight)
}

internal fun gSpotlightLeft(x: Float, width: Float, screen: Float, margin: Float): Float = x.coerceIn(margin, (screen - width - margin).coerceAtLeast(margin))
