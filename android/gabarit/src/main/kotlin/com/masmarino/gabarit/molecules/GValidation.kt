package com.masmarino.gabarit

/** What validates a form ("Save", "Create"…): always at the top, seen without scrolling the page. */
class GValidation(
    /** `LocalGWords`' "Save" without one. */
    val title: String? = null,
    /** False: something is missing, nothing has changed, or it is under way. */
    val enabled: Boolean = true,
    /** What was refused: said under the title, where it is seen even at the top of a long page. */
    val refusal: String? = null,
    val action: () -> Unit,
)
