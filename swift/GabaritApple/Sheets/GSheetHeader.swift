#if canImport(SwiftUI) && os(iOS)
import SwiftUI

// The sheets and pages of a phone (5.2): the header (the cross or the way back, the validation, the title that scrolls
// with the page and shrinks into the bar), a sheet as tall as its content, the stack and the list of a sheet.

/// What validates a form ("Save", "Create"…): always at the top, seen without scrolling the page.
public struct GValidation {
    var title: String
    /// False: something is missing, nothing has changed, or it is under way.
    var enabled: Bool
    /// What was refused: said under the title, where it is seen even at the top of a long page.
    var refusal: String?
    let action: () -> Void

    /// `title`: "Save" without one.
    public init(title: String? = nil, enabled: Bool = true, refusal: String? = nil, action: @escaping () -> Void) {
        self.title = title ?? gText("Save")
        self.enabled = enabled
        self.refusal = refusal
        self.action = action
    }
}

/// A `GValidation`'s button.
public struct GValidationButton: View {
    let validation: GValidation

    public init(_ validation: GValidation) {
        self.validation = validation
    }

    public var body: some View {
        Button(validation.title, action: validation.action)
            // 44 points, the height of the system's way back and cross.
            .buttonStyle(GButtonStyle(variant: .primary, compact: false))
            .keyboardShortcut(.defaultAction)
            .disabled(!validation.enabled)
            .fixedSize()
    }
}

/// A `GValidation`'s refusal, if any.
private struct GValidationRefusal: View {
    let text: String?

    var body: some View {
        if let text {
            Label(text, systemImage: "exclamationmark.triangle.fill")
                .font(GFont.callout).foregroundStyle(GColor.error)
                .frame(maxWidth: .infinity, alignment: .leading)
                .padding(.horizontal, 12).padding(.vertical, 8)
                // It stays under the bar while the page scrolls behind it.
                .background(.regularMaterial, in: .rect(cornerRadius: GRadius.md))
                .padding(.horizontal, GFormMetrics.sheetMargin - 12).padding(.vertical, 4)
        }
    }
}

/// A sheet's cross: the system's, round, in liquid glass, on the left like the way back.
public struct GCloseCross: ToolbarContent {
    let title: String
    let action: () -> Void

    /// `title`: what VoiceOver says ("Close" without one).
    public init(_ title: String? = nil, action: @escaping () -> Void) {
        self.title = title ?? gText("Close")
        self.action = action
    }

    public var body: some ToolbarContent {
        ToolbarItem(placement: .topBarLeading) {
            Button(role: .close, action: action).tint(GColor.textPrimary).accessibilityLabel(title).keyboardShortcut(.cancelAction)
        }
    }
}

public extension EnvironmentValues {
    /// The sheet keeps its whole height, even short: a search, a list that fills.
    @Entry var gSheetFull = false
    /// Under a page or a sheet that carries its own header (`gHeadedSheet`, `gHeadedPage`): what an app gives only to
    /// its main columns stops there.
    @Entry var gHeaded = false
}

extension EnvironmentValues {
    /// What the page's large title follows (`gTitleFollows`).
    @Entry var gTitleScroll: GTitleScroll?
}

/// Where a page's scroll is under its large title. Apart from the page, which is not drawn again at each frame.
@MainActor @Observable
public final class GTitleScroll {
    public init() {}

    /// How far the large title has risen (negative: the page is pulled down).
    var rise: CGFloat = 0
    /// A page whose top does not scroll (a preview laid above the list): its large title goes away at once.
    var folded = false
    /// The large title is under the bar: the small one takes its place there.
    public internal(set) var small = false
    @ObservationIgnored var height: CGFloat = 0
    /// A page says itself which scroll to follow (`gTitleFollows`): the others no longer count.
    @ObservationIgnored var chosen = false

    /// The scroll after which the large title no longer reads.
    static var threshold: CGFloat { GFormMetrics.pageTop + 26 }

    struct Measure: Equatable {
        let y, top, rest: CGFloat

        init(_ g: ScrollGeometry) {
            y = (g.contentOffset.y + g.contentInsets.top).rounded()
            top = g.contentInsets.top
            rest = g.contentSize.height + g.contentInsets.top + g.contentInsets.bottom - g.containerSize.height
        }
    }

    func follow(_ m: Measure) {
        let underTitle = m.top >= height - 1
        let next = underTitle ? min(m.y, height) : 0
        if next != rise { rise = next }
        // Enough content to scroll on once the title is gone, or it would come back at once.
        if underTitle || m.y <= 0 { if folded && m.y <= 0 { folded = false } } else if m.y > 24, m.rest > height + 40 { folded = true }
        let passed = folded || (underTitle && m.y > Self.threshold)
        if passed != small { small = passed }
    }
}

/// The small title, in the middle of the bar, once the large one is under it (as in Settings).
public struct GSmallTitle: View {
    let title: String
    let visible: Bool
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    public init(_ title: String, visible: Bool) {
        self.title = title
        self.visible = visible
    }

    public var body: some View {
        Text(title).font(GFont.headline).foregroundStyle(.gInk).lineLimit(1)
            .opacity(visible ? 1 : 0)
            .animation(reduceMotion ? nil : .easeOut(duration: 0.18), value: visible)
            .accessibilityHidden(!visible)
    }
}

/// A `GSmallTitle` that follows a scroll.
private struct GSmallTitleFollowing: View {
    let title: String
    let scroll: GTitleScroll

    var body: some View { GSmallTitle(title, visible: scroll.small) }
}

/// A page's large title, laid under the bar: it rises with what scrolls, and fades as it goes under.
private struct GLargeTitle: View {
    let title: String
    let summary: String
    let scroll: GTitleScroll
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    var body: some View {
        GPageTitle(title: title, summary: summary)
            .padding(.horizontal, GFormMetrics.sheetMargin).padding(.top, GFormMetrics.pageTop).padding(.bottom, 8)
            .onGeometryChange(for: CGFloat.self) { $0.size.height } action: { scroll.height = $0 }
            .fixedSize(horizontal: false, vertical: true)
            .offset(y: -scroll.rise)
            .frame(height: scroll.folded ? 0 : nil, alignment: .bottom)
            .opacity(scroll.folded ? 0 : 1)
            .mask {
                LinearGradient(stops: [.init(color: .black.opacity(scroll.rise > 0 ? 0 : 1), location: 0),
                                       .init(color: .black, location: 0.16)], startPoint: .top, endPoint: .bottom)
                    // Pulled down, the page keeps its whole title.
                    .padding(.bottom, min(0, scroll.rise))
            }
            .animation(reduceMotion ? nil : .easeOut(duration: 0.2), value: scroll.folded)
            .allowsHitTesting(false)
    }
}

public extension View {
    /// A sheet, in the same format everywhere: the round cross in liquid glass on the left, exactly where the pushed
    /// pages' way back is; the validation, if any, on the right at the same height; the title large below. In a stack
    /// (`GSheetNavigation`), which carries the bar. `close`: what the cross says to VoiceOver; `onClose`: what closing
    /// does before it closes.
    func gHeadedSheet(title: String, summary: String = "", close: String? = nil, onClose: (() -> Void)? = nil,
                      validation: GValidation? = nil) -> some View {
        modifier(GSheetHeader(title: title, summary: summary, closeLabel: close ?? gText("Cancel"), validation: validation, onClose: onClose))
    }

    /// The same header with a way of its own to close, whatever its content (a list, a system form, a scroll).
    /// `onClose` nil: a pushed page, the system's way back instead.
    func gHeadedPage(title: String, summary: String = "", close: String? = nil, validation: GValidation? = nil,
                     onClose: (() -> Void)? = nil) -> some View {
        modifier(GSheetHeader(title: title, summary: summary, closeLabel: close ?? gText("Close"), validation: validation, onClose: nil,
                              close: onClose, pushed: onClose == nil))
    }

    /// The cross of a sheet whose title is in the bar, or in the page.
    func gCloseCross(_ title: String? = nil, action: @escaping () -> Void) -> some View {
        toolbar { GCloseCross(title, action: action) }
    }

    /// A pushed page that is a form: its validation in the bar, at the top right, facing the way back.
    func gValidation(_ validation: GValidation) -> some View {
        toolbar {
            ToolbarItem(placement: .topBarTrailing) { GValidationButton(validation) }.sharedBackgroundVisibility(.hidden)
        }
        .safeAreaInset(edge: .top, spacing: 0) { GValidationRefusal(text: validation.refusal) }
    }

    /// The large title above what scrolls: it goes with the page.
    func gLargeTitle(_ title: String, _ summary: String, _ scroll: GTitleScroll) -> some View {
        safeAreaInset(edge: .top, spacing: 0) { GLargeTitle(title: title, summary: summary, scroll: scroll) }
            .onScrollGeometryChange(for: GTitleScroll.Measure.self) { .init($0) } action: { _, m in
                if !scroll.chosen { scroll.follow(m) }
            }
            .environment(\.gTitleScroll, scroll)
    }

    /// The scroll the large title follows, when the page has another one before (a row of tabs that slides sideways):
    /// iOS follows only the first. On the page's `ScrollView`.
    func gTitleFollows() -> some View { modifier(GTitleFollows()) }

    /// A page whose large title is in its form (`gFormTitle`): the small one, in the bar, once it has scrolled.
    func gSmallTitleOnScroll(_ title: String) -> some View { modifier(GSmallTitleOnScroll(title: title)) }
}

private struct GTitleFollows: ViewModifier {
    @Environment(\.gTitleScroll) private var scroll

    func body(content: Content) -> some View {
        content.onScrollGeometryChange(for: GTitleScroll.Measure.self) { .init($0) } action: { _, m in
            scroll?.chosen = true
            scroll?.follow(m)
        }
    }
}

private struct GSmallTitleOnScroll: ViewModifier {
    let title: String
    @State private var visible = false

    func body(content: Content) -> some View {
        content
            .onScrollGeometryChange(for: Bool.self) { $0.contentOffset.y + $0.contentInsets.top > GTitleScroll.threshold }
                action: { _, passed in visible = passed }
            .toolbar { ToolbarItem(placement: .principal) { GSmallTitle(title, visible: visible) } }
    }
}

/// A sheet: the cross and the validation in the bar, then the title large, which scrolls with the page.
private struct GSheetHeader: ViewModifier {
    let title: String
    let summary: String
    let closeLabel: String
    let validation: GValidation?
    let onClose: (() -> Void)?
    /// What the cross does, instead of closing the sheet.
    var close: (() -> Void)?
    /// A page pushed in the sheet: no cross, the way back.
    var pushed = false
    @Environment(\.dismiss) private var dismiss
    @Environment(\.colorScheme) private var colorScheme
    @Environment(\.gInSheet) private var inSheet
    @Environment(\.gSheetFull) private var full
    @State private var scroll = GTitleScroll()
    @State private var titleHeight: CGFloat = 0
    @State private var contentHeight: CGFloat = 0
    @State private var barHeight: CGFloat = 0

    /// A short sheet stops at the end of its content, and floats at the bottom of the screen; one that scrolls, or a
    /// pushed page, takes the whole height. (On iPad, the sheet is a centred window: no effect.)
    private var height: PresentationDetent {
        guard !pushed, !full, contentHeight > 0 else { return .large }
        let wanted = (barHeight + titleHeight + contentHeight + 12).rounded(.up)
        return wanted < Self.screenHeight * 0.8 ? .height(wanted) : .large
    }

    private static var screenHeight: CGFloat {
        UIApplication.shared.connectedScenes.lazy.compactMap { ($0 as? UIWindowScene)?.screen.bounds.height }.first ?? 0
    }

    func body(content: Content) -> some View {
        if pushed && !inSheet {
            // The same page, opened in a tab: on the app's ground.
            page(content).environment(\.gInSheet, false)
        } else {
            page(content).gSheetGround().preferredColorScheme(colorScheme).environment(\.gInSheet, true)
        }
    }

    private func page(_ content: Content) -> some View {
        content.environment(\.gFormTitle, nil).environment(\.gHeaded, true).frame(maxHeight: .infinity)
            .onScrollGeometryChange(for: CGFloat.self) { $0.contentSize.height } action: { _, height in contentHeight = height }
            .gLargeTitle(title, summary, scroll)
            .background(alignment: .top) {
                // Its height (the refusal included), for the sheet's: the large title itself moves.
                VStack(spacing: 0) {
                    GPageTitle(title: title, summary: summary)
                        .padding(.horizontal, GFormMetrics.sheetMargin).padding(.top, GFormMetrics.pageTop).padding(.bottom, 8)
                    GValidationRefusal(text: validation?.refusal)
                }
                .fixedSize(horizontal: false, vertical: true).hidden().accessibilityHidden(true)
                .onGeometryChange(for: CGFloat.self) { $0.size.height } action: { titleHeight = $0 }
            }
            .safeAreaInset(edge: .top, spacing: 0) { GValidationRefusal(text: validation?.refusal) }
        .onGeometryChange(for: CGFloat.self) { $0.safeAreaInsets.top } action: { barHeight = $0 }
        // The height chosen is always the wanted one: changed while opening, iOS sometimes kept the previous.
        .presentationDetents([height], selection: Binding { height } set: { _ in })
        .navigationTitle(title)
        .navigationBarTitleDisplayMode(.inline)
        .gFrameToolbar()
        .toolbar {
            if !pushed {
                GCloseCross(closeLabel) {
                    if let close { close(); return }
                    onClose?()
                    dismiss()
                }
            }
            // The large title is in the page; the small one appears here once it has scrolled.
            ToolbarItem(placement: .principal) { GSmallTitleFollowing(title: title, scroll: scroll) }
            if let validation {
                ToolbarItem(placement: .topBarTrailing) { GValidationButton(validation) }.sharedBackgroundVisibility(.hidden)
            }
        }
    }
}

/// A system list in a sheet (sliding a row, unfolding a folder): on the sheet's ground, its rows in the colour of
/// Gabarit's cards.
public struct GSheetList<Content: View>: View {
    @ViewBuilder let content: Content

    public init(@ViewBuilder content: () -> Content) {
        self.content = content()
    }

    public var body: some View {
        List { Group { content }.listRowBackground(GColor.textPrimary.opacity(0.07)) }.scrollContentBackground(.hidden)
    }
}

/// A sheet's navigation stack (its pages can push others), whose header lays the ground: its bar on the page's grey.
public struct GSheetNavigation<Root: View>: View {
    var path: Binding<NavigationPath>?
    @ViewBuilder let root: Root

    public init(path: Binding<NavigationPath>? = nil, @ViewBuilder root: () -> Root) {
        self.path = path
        self.root = root()
    }

    public var body: some View {
        Group {
            if let path { NavigationStack(path: path) { root } } else { NavigationStack { root } }
        }
        .environment(\.gInSheet, true)
    }
}
#endif
