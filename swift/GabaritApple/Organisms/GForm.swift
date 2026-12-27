#if canImport(SwiftUI)
import SwiftUI

public struct GFormTitle {
    public var title: String
    public var summary: String
    public var back: String?
    public var onBack: (() -> Void)?

    public init(title: String, summary: String, back: String? = nil, onBack: (() -> Void)? = nil) {
        self.title = title
        self.summary = summary
        self.back = back
        self.onBack = onBack
    }
}

public extension EnvironmentValues {
    @Entry var gFormTitle: GFormTitle?
}

public struct GForm<Content: View>: View {
    @ViewBuilder let content: Content
    @Environment(\.gFormTitle) private var page

    public init(@ViewBuilder content: () -> Content) {
        self.content = content()
    }

    public var body: some View {
        let margin = page == nil ? GFormMetrics.sheetMargin : GFormMetrics.pageMargin
        ScrollView {
            VStack(alignment: .leading, spacing: 0) {
                if let page { header(page) }
                VStack(alignment: .leading, spacing: GFormMetrics.sectionSpacing) {
                    ForEach(sections: content) { section in
                        GFormSection(section: section)
                    }
                }
            }
            .frame(maxWidth: GFormMetrics.readable, alignment: .leading)
            .padding(.horizontal, margin)
            .padding(.top, page == nil ? 16 : GFormMetrics.pageTop)
            .padding(.bottom, 48)
            .frame(maxWidth: .infinity, alignment: .leading)
        }
        .scrollBounceBehavior(.basedOnSize)
        .labeledContentStyle(GLabeledContentStyle())
        .textFieldStyle(GTextFieldStyle(bare: true))
        // On the whole form: a row's own styles are resolved before its card sets it.
        .environment(\.gFormCardRow, true)
        .gControls()
        .labelStyle(GFormRowLabelStyle())
        .gPageGround()
    }

    @ViewBuilder private func header(_ page: GFormTitle) -> some View {
        if let back = page.back, let onBack = page.onBack {
            Button(action: onBack) {
                GLive { hovering, pressed in
                    Label(back, systemImage: "chevron.left")
                        .opacity(pressed ? 0.6 : 1)
                        .labelStyle(GCompactLabelStyle())
                        .font(GFont.callout.weight(.medium))
                        .foregroundStyle(.gAccentText)
                        .underline(hovering)
                        .contentShape(Rectangle())
                }
            }
            .buttonStyle(GLiveStyle())
            .keyboardShortcut("[", modifiers: .command)
            .help(gText("Back to \(back) (⌘[)"))
            .padding(.bottom, 10)
            .frame(minHeight: GFormMetrics.touchTarget)
        }
        GPageTitle(title: page.title, summary: page.summary).padding(.bottom, 28)
    }
}

private struct GFormSection: View {
    let section: SectionConfiguration

    var body: some View {
        let rows = section.content
        let bare = !rows.isEmpty && rows.allSatisfy { $0.containerValues.gFormBare }
        if !rows.isEmpty || !section.header.isEmpty || !section.footer.isEmpty {
            VStack(alignment: .leading, spacing: 8) {
                if !section.header.isEmpty {
                    section.header
                        .font(GFont.headline)
                        .foregroundStyle(.gInk)
                        .labelStyle(GHeaderLabelStyle())
                        .accessibilityAddTraits(.isHeader)
                        .padding(.bottom, 4)
                }
                if bare {
                    VStack(alignment: .leading, spacing: 12) {
                        ForEach(rows) { $0.frame(maxWidth: .infinity, alignment: .leading) }
                    }
                } else if !rows.isEmpty {
                    card(rows)
                }
                if !section.footer.isEmpty {
                    section.footer
                        .font(GFont.callout)
                        .foregroundStyle(.gInk2)
                        .fixedSize(horizontal: false, vertical: true)
                        .padding(.horizontal, 2)
                }
            }
        }
    }

    private func card(_ rows: SubviewsCollection) -> some View {
        let shape = RoundedRectangle(cornerRadius: GRadius.glass, style: .continuous)
        return VStack(spacing: 2) {
            ForEach(rows) { row in
                if row.containerValues.gFormBare {
                    row.frame(maxWidth: .infinity, alignment: .leading).padding(12)
                } else {
                    GFormCardRow {
                        row
                            .frame(maxWidth: .infinity, minHeight: GFormMetrics.rowHeight - 16, alignment: .leading)
                            .contentShape(Rectangle())
                            .padding(.horizontal, 16)
                            .padding(.vertical, 8)
                    }
                }
            }
        }
        .padding(.vertical, 4)
        .gCardDepth(shape)
        .modifier(GNestedCard(shape: shape))
    }
}

public struct GFormButtons<Content: View>: View {
    var leading: Bool
    @ViewBuilder let content: Content

    public init(leading: Bool = false, @ViewBuilder content: () -> Content) {
        self.leading = leading
        self.content = content()
    }

    public var body: some View {
        ViewThatFits(in: .horizontal) {
            HStack(spacing: 8) {
                if !leading { Spacer(minLength: 0) }
                content
                if leading { Spacer(minLength: 0) }
            }
            VStack(alignment: .leading, spacing: 8) { content }
        }
        .environment(\.gFormCardRow, false)
    }
}
#endif
