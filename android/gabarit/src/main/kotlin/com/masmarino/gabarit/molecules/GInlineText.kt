package com.masmarino.gabarit

import androidx.compose.foundation.text.InlineTextContent
import androidx.compose.runtime.Immutable
import androidx.compose.ui.text.AnnotatedString

/** Words that may hold pictures (emoji of the app's own), drawn in the text's line. */
@Immutable
data class GInlineText(val text: AnnotatedString, val images: Map<String, InlineTextContent> = emptyMap())
