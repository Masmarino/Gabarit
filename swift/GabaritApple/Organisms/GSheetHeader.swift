#if canImport(SwiftUI) && os(iOS)
import SwiftUI

public struct GValidation {
    var title: String
    var enabled: Bool
    var refusal: String?
    let action: () -> Void

    public init(title: String? = nil, enabled: Bool = true, refusal: String? = nil, action: @escaping () -> Void) {
        self.title = title ?? gText("Save")
        self.enabled = enabled
        self.refusal = refusal
        self.action = action
    }
}

struct GValidationButton: View {
    let validation: GValidation

    init(_ validation: GValidation) {
        self.validation = validation
    }

    var body: some View {
        Button(validation.title, action: validation.action)
            .buttonStyle(GButtonStyle(variant: .primary, compact: false))
            .keyboardShortcut(.defaultAction)
            .disabled(!validation.enabled)
            .fixedSize()
    }
}

private struct GValidationRefusal: View {
    let text: String?

    var body: some View {
        if let text {
            Label(text, systemImage: "exclamationmark.triangle.fill")
                .font(GFont.callout).foregroundStyle(GColor.error)
                .frame(maxWidth: .infinity, alignment: .leading)
                .padding(.horizontal, 12).padding(.vertical, 8)
                .background(.regularMaterial, in: .rect(cornerRadius: GRadius.md))
                .padding(.horizontal, GFormMetrics.sheetMargin - 12).padding(.vertical, 4)
        }
    }
}

public struct GCloseCross: ToolbarContent {
    let title: String
    let action: () -> Void
    /// At the end of the title's row on a large iPad, as in a desktop window.
    @Environment(\.gControlFace) private var face

    public init(_ title: String? = nil, action: @escaping () -> Void) {
        self.title = title ?? gText("Close")
        self.action = action
    }

    public var body: some ToolbarContent {
        ToolbarItem(placement: face == .flat ? .topBarTrailing : .topBarLeading) {
            Button(role: .close, action: action).tint(GColor.textPrimary).accessibilityLabel(title).keyboardShortcut(.cancelAction)
        }
    }
}

public extension EnvironmentValues {
    @Entry var gSheetFull = false
    @Entry var gHeaded = false
}

extension EnvironmentValues {
    @Entry var gTitleScroll: GTitleScroll?
}

@MainActor @Observable
public final class GTitleScroll {
    public init() {}

    var rise: CGFloat = 0
    var folded = false
    public internal(set) var small = false
    @ObservationIgnored var height: CGFloat = 0
    @ObservationIgnored var chosen = false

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
        // A list that does not run under the title folds it instead, if enough content is left to scroll.
        if underTitle || m.y <= 0 { if folded && m.y <= 0 { folded = false } } else if m.y > 24, m.rest > height + 40 { folded = true }
        let passed = folded || (underTitle && m.y > Self.threshold)
        if passed != small { small = passed }
    }
}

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

private struct GSmallTitleFollowing: View {
    let title: String
    let scroll: GTitleScroll

    var body: some View { GSmallTitle(title, visible: scroll.small) }
}

/// The title on the row of the bar's buttons: how far it goes up, and the room it leaves them at the end.
private struct GRaisedTitle: Equatable {
    static let top: CGFloat = 14
    let bar, buttons: CGFloat

    var rise: CGFloat { max(0, bar - Self.top) }
}

private struct GMarginedTitle: View {
    let title: String
    let summary: String
    var raised: GRaisedTitle?

    var body: some View {
        if let raised {
            GPageTitle(title: title, summary: summary)
                .padding(.leading, GFormMetrics.sheetMargin).padding(.trailing, raised.buttons).padding(.bottom, 12)
                // Never shorter than the bar: the content starts under the buttons.
                .frame(maxWidth: .infinity, minHeight: raised.rise + 8, alignment: .topLeading)
        } else {
            GPageTitle(title: title, summary: summary)
                .padding(.horizontal, GFormMetrics.sheetMargin).padding(.top, GFormMetrics.pageTop).padding(.bottom, 8)
        }
    }
}

private struct GLargeTitle: View {
    let title: String
    let summary: String
    let scroll: GTitleScroll
    var raised: GRaisedTitle?
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    var body: some View {
        GMarginedTitle(title: title, summary: summary, raised: raised)
            .onGeometryChange(for: CGFloat.self) { $0.size.height } action: { scroll.height = $0 }
            .fixedSize(horizontal: false, vertical: true)
            .offset(y: -scroll.rise)
            .frame(height: scroll.folded ? 0 : nil, alignment: .bottom)
            .opacity(scroll.folded ? 0 : 1)
            .mask {
                LinearGradient(stops: [.init(color: .black.opacity(scroll.rise > 0 ? 0 : 1), location: 0),
                                       .init(color: .black, location: 0.16)], startPoint: .top, endPoint: .bottom)
                    .padding(.bottom, min(0, scroll.rise))
            }
            .padding(.top, scroll.folded ? 0 : -(raised?.rise ?? 0))
            .animation(reduceMotion ? nil : .easeOut(duration: 0.2), value: scroll.folded)
            .allowsHitTesting(false)
    }
}

public extension View {
    func gHeadedSheet(title: String, summary: String = "", close: String? = nil, onClose: (() -> Void)? = nil,
                      validation: GValidation? = nil) -> some View {
        modifier(GSheetHeader(title: title, summary: summary, closeLabel: close ?? gText("Cancel"), validation: validation, onClose: onClose))
    }

    func gHeadedPage(title: String, summary: String = "", close: String? = nil, validation: GValidation? = nil,
                     onClose: (() -> Void)? = nil) -> some View {
        modifier(GSheetHeader(title: title, summary: summary, closeLabel: close ?? gText("Close"), validation: validation, onClose: nil,
                              close: onClose, pushed: onClose == nil))
    }

    func gCloseCross(_ title: String? = nil, action: @escaping () -> Void) -> some View {
        toolbar { GCloseCross(title, action: action) }
    }

    func gValidation(_ validation: GValidation) -> some View {
        toolbar {
            ToolbarItem(placement: .topBarTrailing) { GValidationButton(validation) }.sharedBackgroundVisibility(.hidden)
        }
        .safeAreaInset(edge: .top, spacing: 0) { GValidationRefusal(text: validation.refusal) }
    }

    func gLargeTitle(_ title: String, _ summary: String, _ scroll: GTitleScroll) -> some View {
        gLargeTitle(title, summary, scroll, raised: nil)
    }

    fileprivate func gLargeTitle(_ title: String, _ summary: String, _ scroll: GTitleScroll, raised: GRaisedTitle?) -> some View {
        safeAreaInset(edge: .top, spacing: 0) { GLargeTitle(title: title, summary: summary, scroll: scroll, raised: raised) }
            .onScrollGeometryChange(for: GTitleScroll.Measure.self) { .init($0) } action: { _, m in
                if !scroll.chosen { scroll.follow(m) }
            }
            .environment(\.gTitleScroll, scroll)
    }

    /// Names the scroll view the title follows, when the sheet has several.
    func gTitleFollows() -> some View { modifier(GTitleFollows()) }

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

private struct GSheetHeader: ViewModifier {
    let title: String
    let summary: String
    let closeLabel: String
    let validation: GValidation?
    let onClose: (() -> Void)?
    var close: (() -> Void)?
    var pushed = false
    @Environment(\.dismiss) private var dismiss
    @Environment(\.colorScheme) private var colorScheme
    @Environment(\.gInSheet) private var inSheet
    @Environment(\.gSheetFull) private var full
    @Environment(\.gControlFace) private var face
    @State private var scroll = GTitleScroll()
    @State private var titleHeight: CGFloat = 0
    @State private var contentHeight: CGFloat = 0
    @State private var barHeight: CGFloat = 0

    private var height: PresentationDetent {
        guard !pushed, !full, contentHeight > 0 else { return .large }
        let wanted = (barHeight - (raised?.rise ?? 0) + titleHeight + contentHeight + 12).rounded(.up)
        return wanted < Self.screenHeight * 0.8 ? .height(wanted) : .large
    }

    /// Large iPad: the title shares the row of the cross, which leaves the height to the content.
    private var raised: GRaisedTitle? {
        guard face == .flat, !pushed else { return nil }
        return GRaisedTitle(bar: barHeight, buttons: validation == nil ? 72 : 210)
    }

    private static var screenHeight: CGFloat {
        UIApplication.shared.connectedScenes.lazy.compactMap { ($0 as? UIWindowScene)?.screen.bounds.height }.first ?? 0
    }

    func body(content: Content) -> some View {
        if pushed && !inSheet {
            page(content).environment(\.gInSheet, false)
        } else {
            page(content).gSheetGround().preferredColorScheme(colorScheme).environment(\.gInSheet, true)
        }
    }

    private func page(_ content: Content) -> some View {
        content.environment(\.gFormTitle, nil).environment(\.gHeaded, true).frame(maxHeight: .infinity)
            .onScrollGeometryChange(for: CGFloat.self) { $0.contentSize.height } action: { _, height in contentHeight = height }
            .gLargeTitle(title, summary, scroll, raised: raised)
            .background(alignment: .top) {
                VStack(spacing: 0) {
                    GMarginedTitle(title: title, summary: summary, raised: raised)
                    GValidationRefusal(text: validation?.refusal)
                }
                .fixedSize(horizontal: false, vertical: true).hidden().accessibilityHidden(true)
                .onGeometryChange(for: CGFloat.self) { $0.size.height } action: { titleHeight = $0 }
            }
            .safeAreaInset(edge: .top, spacing: 0) { GValidationRefusal(text: validation?.refusal) }
            .onGeometryChange(for: CGFloat.self) { $0.safeAreaInsets.top } action: { barHeight = $0 }
            // Bound to its own height: the sheet follows its content without the reader choosing a size.
            .presentationDetents([height], selection: Binding { height } set: { _ in })
            .navigationTitle(title)
            .navigationBarTitleDisplayMode(.inline)
            .gFrameToolbar()
            .toolbar {
                ToolbarItem(placement: .principal) { GSmallTitleFollowing(title: title, scroll: scroll) }
                if let validation {
                    ToolbarItem(placement: .topBarTrailing) { GValidationButton(validation) }.sharedBackgroundVisibility(.hidden)
                }
                if !pushed {
                    GCloseCross(closeLabel) {
                        if let close { close(); return }
                        onClose?()
                        dismiss()
                    }
                }
            }
    }
}

public struct GSheetList<Content: View>: View {
    @ViewBuilder let content: Content

    public init(@ViewBuilder content: () -> Content) {
        self.content = content()
    }

    public var body: some View {
        List { Group { content }.listRowBackground(GColor.textPrimary.opacity(0.07)) }.scrollContentBackground(.hidden)
    }
}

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
