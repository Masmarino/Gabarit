package com.masmarino.gabarit

import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBars
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.layout.windowInsetsTopHeight
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.nestedscroll.nestedScroll
import androidx.compose.ui.layout.layout
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

// The sheets and pages of a phone, as on the iPhone (5.2): the cross (or the way back) on the left of the bar, the
// validation on the right, the title large below with its sentence, then the sections. Sheets rise from the bottom; the
// back gesture closes them.

/** Gabarit's own words on the bars of 5.2, in the app's language (`LocalGWords`). */
@Immutable
data class GWords(val close: String = "Close", val back: String = "Back", val save: String = "Save", val on: String = "On",
                  val clear: String = "Clear the search")

val LocalGWords = staticCompositionLocalOf { GWords() }

/** Closes the sheet one is in (set by the sheet that rises from the bottom); null outside a sheet. */
val LocalGSheetClose = compositionLocalOf<(() -> Unit)?> { null }

/** The corners of the sheet one is in, for what follows its edge; null outside a panel that rises from the bottom. */
val LocalGSheetShape = compositionLocalOf<RoundedCornerShape?> { null }

/** The page is the first of its sheet (false: a stacked page, which shows the way back). */
val LocalGSheetRoot = compositionLocalOf { true }

/** The first page of a tablet's pane: its column stays beside it, going back makes no sense (as on the iPad). */
val LocalGNoBack = compositionLocalOf { false }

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

/** The height of all that a sheet's bar carries. */
private val BAR = 44.dp

/** A sheet's round button (cross, way back): 44, in liquid glass, as the iPhone's bar. */
@Composable
fun GSheetBarButton(icon: String, title: String, onClick: () -> Unit) {
    Box(Modifier.size(BAR).gLiquidGlass(CircleShape, shadow = false, keepGlass = true).clip(CircleShape)
        .clickable(role = Role.Button, onClick = onClick).semantics { contentDescription = title }, contentAlignment = Alignment.Center) {
        GIcon(icon, size = 18f, color = G.colors.ink)
    }
}

/**
 * A page's bar button: 36, in true liquid glass, as the iPhone's bar; in a sheet, the size of its bar. `isOn`: a ground and an
 * icon in the accent. `backdrop`: what scrolls under the bar, blurred by the glass.
 */
@Composable
fun GBarButton(icon: String, title: String, isOn: Boolean = false, backdrop: GBackdrop? = null, onClick: () -> Unit) {
    val onLiquid = LocalGOnLiquid.current
    if (LocalGInSheet.current && !isOn && !onLiquid) { GSheetBarButton(icon, title, onClick); return }
    val on = LocalGWords.current.on
    Box(Modifier.size(36.dp).then(if (onLiquid) Modifier else Modifier.gLiquidGlass(CircleShape, backdrop, shadow = false, keepGlass = true)).clip(CircleShape)
        .then(if (isOn) Modifier.background(G.colors.accent.copy(alpha = 0.2f)) else Modifier)
        .clickable(role = Role.Button, onClick = onClick).semantics {
            contentDescription = title
            if (isOn) stateDescription = on
        }, contentAlignment = Alignment.Center) {
        GIcon(icon, size = 18f, color = if (isOn) G.colors.accent else G.colors.ink)
    }
}

/** A sheet's bar, the same everywhere: the cross or the way back on the left, in the same place; the validation on the right. */
@Composable
fun GSheetBar(onClose: (() -> Unit)?, closeTitle: String = LocalGWords.current.close, onBack: (() -> Unit)? = null,
              validation: GValidation? = null, actions: @Composable RowScope.() -> Unit = {}) {
    var left by remember { mutableIntStateOf(0) }
    var right by remember { mutableIntStateOf(0) }
    val words = LocalGWords.current
    Box(Modifier.fillMaxWidth().padding(horizontal = 16.dp).heightIn(min = BAR), contentAlignment = Alignment.CenterStart) {
        LocalGTitleFold.current?.let { SmallTitle(it, { left }, { right }) }
        Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
            Box(Modifier.onSizeChanged { left = it.width }) {
                if (onBack != null) GSheetBarButton("chevron.left", words.back, onBack)
                else if (onClose != null) GSheetBarButton("xmark", closeTitle, onClose)
            }
            Spacer(Modifier.weight(1f))
            Row(Modifier.onSizeChanged { right = it.width }, verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                actions()
                if (validation != null) GButton(validation.title ?: words.save, validation.action, variant = GButtonVariant.Primary, compact = false,
                    enabled = validation.enabled)
            }
        }
    }
}

/** The small title, in the middle of the bar; moved aside if it must be, never under a button. */
@Composable
private fun SmallTitle(fold: GTitleFold, left: () -> Int, right: () -> Int) {
    val strength by animateFloatAsState(if (fold.small) 1f else 0f, tween(180), label = "small title")
    if (strength == 0f) return
    Text(fold.title, style = G.type.headline.copy(fontSize = 17.sp), color = G.colors.ink, maxLines = 1, overflow = TextOverflow.Ellipsis,
        modifier = Modifier.semantics { heading() }.graphicsLayer { alpha = strength }.layout { measurable, c ->
            val margin = 10.dp.roundToPx()
            val start = left() + margin
            val end = (c.maxWidth - right() - margin).coerceAtLeast(start)
            val p = measurable.measure(c.copy(minWidth = 0, maxWidth = end - start))
            layout(c.maxWidth, p.height) { p.place(((c.maxWidth - p.width) / 2).coerceIn(start, end - p.width), 0) }
        })
}

/** A sheet page's title and its sentence, at the iPhone's sizes and spaces. */
@Composable
fun GSheetLargeTitle(title: String, summary: String? = null) = GFoldingTitle(title) {
    Column(Modifier.fillMaxWidth().padding(start = 20.dp, end = 20.dp, top = 24.dp, bottom = 12.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
        Text(title, style = G.type.title, color = G.colors.ink, modifier = Modifier.semantics { heading() })
        if (!summary.isNullOrEmpty()) Text(summary, style = G.type.body, color = G.colors.ink2)
    }
}

/** A validation's refusal, under the title. */
@Composable
private fun Refusal(validation: GValidation?) {
    validation?.refusal?.let {
        Text(it, style = G.type.callout, color = GTone.Error.base, modifier = Modifier.padding(horizontal = 20.dp, vertical = 4.dp))
    }
}

/**
 * A panel that rises from the bottom: as tall as its content, or the whole height if it scrolls. `underBar`: what scrolls
 * goes under Android's navigation bar (the content leaves its room at the end). `full`: always the whole height, for a
 * content that scrolls without being able to say its own. `edgeToEdge`: the content starts at the very top, under the
 * handle (a card's banner). `fixed`: neither a swipe nor a touch beside it closes it.
 */
@Composable
fun GContentSheet(onClose: () -> Unit, underBar: Boolean = false, fixed: Boolean = false, full: Boolean = false, edgeToEdge: Boolean = false,
                  content: @Composable ColumnScope.() -> Unit) {
    GBottomSheet(onDismiss = onClose, modifier = Modifier.statusBarsPadding().padding(top = 18.dp), handle = false,
        ground = Color.Transparent, dismissible = !fixed, contentWindowInsets = { WindowInsets(0) }) {
        var short by remember { mutableStateOf(false) }
        Box(Modifier.gSheetMargin(short).then(if (full) Modifier.fillMaxSize() else Modifier.gContentHeight(short) { short = it })
            .clip(gSheetCorners(short)).gPageGround()) {
            val fold = remember { GTitleFold { !short } }
            CompositionLocalProvider(LocalGSheetShape provides gSheetCorners(short), LocalGTitleFold provides fold) {
                Column(Modifier.fillMaxSize().nestedScroll(fold.connection).padding(top = if (edgeToEdge) 0.dp else 16.dp)
                    .then(if (underBar) Modifier else Modifier.navigationBarsPadding()), content = content)
            }
            Box(Modifier.align(Alignment.TopCenter).padding(top = 6.dp).size(width = 36.dp, height = 5.dp)
                .background(G.colors.border, RoundedCornerShape(3.dp)))
        }
    }
}

/** The header of a `GContentSheet`: the same bar and the same title as a sheet's page. */
@Composable
fun GSheetHeader(title: String, summary: String? = null, onClose: () -> Unit, validation: GValidation? = null,
                 actions: @Composable RowScope.() -> Unit = {}) {
    GSheetBar(onClose, validation = validation, actions = actions)
    GSheetLargeTitle(title, summary)
    Refusal(validation)
}

/** A page's header: its bar, then the title large, its sentence, and the validation's refusal if any. */
@Composable
fun GPageHeader(
    title: String,
    summary: String? = null,
    onBack: (() -> Unit)? = null,
    onClose: (() -> Unit)? = null,
    closeTitle: String = LocalGWords.current.close,
    validation: GValidation? = null,
    actions: @Composable RowScope.() -> Unit = {},
) {
    val sheet = LocalGSheetClose.current
    val back = if (LocalGSheetRoot.current) null else onBack
    val close = onClose ?: if (back != null) null else sheet ?: onBack
    Column(Modifier.fillMaxWidth()) {
        // Full screen: the status bar's room, on the ground; in a sheet, nothing.
        Spacer(Modifier.fillMaxWidth().windowInsetsTopHeight(WindowInsets.statusBars))
        Column(Modifier.padding(top = if (sheet != null) 16.dp else 6.dp)) {
            GSheetBar(close, closeTitle, back, validation, actions)
            GSheetLargeTitle(title, summary)
            Refusal(validation)
        }
    }
}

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

/**
 * A form that scrolls under the navigation bar. `sectionGaps` false: the list puts no space between its items, for a page
 * whose sections are laid row by row (`gFormSectionRows`, which brings its own).
 */
@Composable
fun GLazyForm(modifier: Modifier = Modifier, sectionGaps: Boolean = true, content: LazyListScope.() -> Unit) {
    val list = rememberLazyListState()
    GTellSheetHeight(list)
    LazyColumn(
        modifier.fillMaxSize(), state = list,
        contentPadding = PaddingValues(start = GFormMetrics.pageMargin, end = GFormMetrics.pageMargin, top = 16.dp, bottom = 12.dp),
        verticalArrangement = Arrangement.spacedBy(if (sectionGaps) GFormMetrics.sectionSpacing else 0.dp),
    ) {
        content()
        gNavigationBarSpace()
    }
}

/**
 * A page's top bar on the ground: a single row under the status bar, the round way back on the left, the title (17), round
 * buttons of 36, 8 apart. In a sheet: the sheets' bar, and the title large below. `floating`: liquid glass over the
 * content (`GTopBar`).
 */
@Composable
fun GPageBar(
    title: String? = null,
    subtitle: String? = null,
    onBack: (() -> Unit)? = null,
    center: (@Composable () -> Unit)? = null,
    /** Right after the way back, on the left (a conversation's header). */
    start: (@Composable () -> Unit)? = null,
    /** The app's logo, on the left of the title. */
    logo: (@Composable () -> Unit)? = null,
    floating: Boolean = false,
    modifier: Modifier = Modifier,
    /** A sheet: the cross, instead of the way back. */
    onClose: (() -> Unit)? = null,
    /** A sheet: what validates the form, on the right. */
    validation: GValidation? = null,
    actions: @Composable RowScope.() -> Unit = {},
) {
    val back = if (LocalGNoBack.current) null else onBack
    val words = LocalGWords.current
    if (!floating && (LocalGInSheet.current || onClose != null) && start == null && center == null && logo == null) {
        Column(modifier.fillMaxWidth().windowInsetsPadding(WindowInsets.statusBars).padding(top = 16.dp)) {
            GSheetBar(onClose, onBack = back, validation = validation, actions = actions)
            if (title != null) GSheetLargeTitle(title, subtitle)
        }
        return
    }
    if (floating) {
        GTopBar(modifier = modifier, floating = true, title = if (start == null) title else null, subtitle = subtitle, back = back, backTitle = words.back,
            leading = {
                if (logo != null && back == null) { logo(); Spacer(Modifier.width(4.dp)) }
                start?.invoke()
            },
            center = center, trailing = actions)
        return
    }
    val colors = G.colors
    CompositionLocalProvider(LocalContentColor provides colors.ink) {
        Box(modifier.fillMaxWidth().windowInsetsPadding(WindowInsets.statusBars)
            .padding(start = if (back != null) 10.dp else 16.dp, end = 12.dp, top = 4.dp, bottom = 4.dp).heightIn(min = 48.dp),
            contentAlignment = Alignment.CenterStart) {
            Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                if (back != null) { GBarButton("chevron.left", words.back, onClick = back); Spacer(Modifier.width(8.dp)) }
                if (logo != null && back == null) { logo(); Spacer(Modifier.width(8.dp)) }
                start?.invoke()
                if (start == null && title != null && center == null) {
                    Column(Modifier.weight(1f).semantics(mergeDescendants = true) { heading() }) {
                        Text(title, style = G.type.headline.copy(fontSize = 17.sp), color = colors.ink, maxLines = 1, overflow = TextOverflow.Ellipsis)
                        if (!subtitle.isNullOrEmpty()) Text(subtitle, style = G.type.caption, color = colors.ink2, maxLines = 1)
                    }
                } else Spacer(Modifier.weight(1f))
                Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp), content = actions)
            }
            if (center != null) Box(Modifier.align(Alignment.Center)) { center() }
        }
    }
}
