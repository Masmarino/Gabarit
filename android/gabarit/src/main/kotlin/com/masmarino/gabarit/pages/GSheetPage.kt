package com.masmarino.gabarit

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier

/** A form's page in a sheet: its header, then its sections, which scroll. */
@Composable
fun GSheetPage(
    title: String,
    summary: String,
    onBack: (() -> Unit)? = null,
    actions: @Composable RowScope.() -> Unit = {},
    /** The page is a form: its validation at the top right, facing the cross or the way back. */
    validation: GValidation? = null,
    sectionGaps: Boolean = true,
    content: LazyListScope.() -> Unit,
) {
    // The keyboard open: the page stops above it, and the field being written comes up (no double effect under a page that
    // already counts it). Closed, the form scrolls under Android's navigation bar.
    GTitledPage {
        Column(Modifier.fillMaxSize().gPageGround().imePadding()) {
            GPageHeader(title, summary, onBack = onBack, validation = validation, actions = actions)
            GLazyForm(sectionGaps = sectionGaps, content = content)
        }
    }
}
