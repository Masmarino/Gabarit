#if canImport(SwiftUI)
import SwiftUI

struct GCommandPaletteView: View {
    @Binding var isPresented: Bool
    let prompt: String
    let groups: [GCommandGroup]
    @State private var query = ""
    @State private var activeID: String?
    @State private var shown: [GCommandGroup] = []
    @State private var pointer: CGPoint?
    @FocusState private var fieldFocused: Bool

    init(isPresented: Binding<Bool>, prompt: String? = nil, groups: [GCommandGroup]) {
        _isPresented = isPresented
        self.prompt = prompt ?? gText("Search")
        self.groups = groups
    }

    private func filtered() -> [GCommandGroup] {
        groups.compactMap { group in
            let entries = group.items.map { GCommandSearch.Entry(id: $0.id, label: $0.label, detail: $0.detail, keywords: $0.keywords) }
            let kept = GCommandSearch.filter(entries, query: query, limit: query.isEmpty ? 6 : 8).map(\.id)
            let byID = Dictionary(group.items.map { ($0.id, $0) }, uniquingKeysWith: { first, _ in first })
            let items = kept.compactMap { byID[$0] }
            return items.isEmpty ? nil : GCommandGroup(title: group.title, items: items)
        }
    }

    private var ordered: [GCommandItem] { shown.flatMap(\.items) }

    var body: some View {
        ZStack(alignment: .top) {
            Color.black.opacity(0.35)
                .ignoresSafeArea()
                .onTapGesture(perform: close)
                .accessibilityHidden(true)
            palette
                .padding(.horizontal, 16)
                .padding(.top, 72)
        }
        .onChange(of: query, initial: true) {
            shown = filtered()
            activeID = ordered.first?.id
        }
        .onChange(of: groups.map { $0.items.map(\.id) }) {
            shown = filtered()
            if !ordered.contains(where: { $0.id == activeID }) { activeID = ordered.first?.id }
        }
        .onAppear { fieldFocused = true }
    }

    private var palette: some View {
        let shape = RoundedRectangle(cornerRadius: GRadius.glass, style: .continuous)
        return VStack(spacing: 0) {
            field
            results
        }
        .frame(maxWidth: 620)
        .clipShape(shape)
        .gGlass(.thick, in: shape)
        .accessibilityElement(children: .contain)
        .accessibilityLabel(gText("Quick search"))
        .accessibilityAddTraits(.isModal)
        .accessibilityAction(.escape, close)
    }

    private var field: some View {
        HStack(spacing: 10) {
            Image(systemName: "magnifyingglass").foregroundStyle(GColor.textSecondary).accessibilityHidden(true)
            TextField("", text: $query, prompt: Text(prompt).foregroundStyle(GColor.textDiscret))
                .textFieldStyle(.plain)
                .font(GFont.body)
                .foregroundStyle(GColor.textPrimary)
                .tint(GAccentStyle(.accent))
                .focused($fieldFocused)
                .autocorrectionDisabled()
                #if os(iOS)
                .textInputAutocapitalization(.never)
                .submitLabel(.go)
                #endif
                .onSubmit(runActive)
                .accessibilityLabel(gText("Quick search"))
            Text(gText("Esc")).font(GFont.mono).foregroundStyle(GColor.textDiscret)
                .onTapGesture(perform: close)
                .accessibilityHidden(true)
        }
        .padding(.horizontal, 16)
        .frame(height: 52)
        .onKeyPress(.downArrow) { move(1); return .handled }
        .onKeyPress(.upArrow) { move(-1); return .handled }
        .onKeyPress(.escape) { close(); return .handled }
    }

    @ViewBuilder private var results: some View {
        if shown.isEmpty {
            Text(gText("Nothing matches."))
                .font(GFont.subheadline).foregroundStyle(GColor.textSecondary)
                .frame(maxWidth: .infinity).padding(24)
        } else {
            ScrollViewReader { proxy in
                ScrollView {
                    LazyVStack(alignment: .leading, spacing: 2) {
                        ForEach(shown) { group in
                            Text(group.title).textCase(.uppercase)
                                .font(GFont.caption2.weight(.semibold)).tracking(0.8)
                                .foregroundStyle(GColor.textSecondary)
                                .padding(.horizontal, 10).padding(.top, 10).padding(.bottom, 2)
                                .accessibilityAddTraits(.isHeader)
                            ForEach(group.items) { item in row(item).id(item.id) }
                        }
                    }
                    .padding(8)
                }
                .frame(maxHeight: 420)
                .onChange(of: activeID) { _, id in if let id { proxy.scrollTo(id) } }
            }
        }
    }

    private func row(_ item: GCommandItem) -> some View {
        let active = item.id == activeID
        return Button { run(item) } label: {
            HStack(spacing: 10) {
                Image(systemName: item.icon)
                    .font(GFont.subheadline)
                    .foregroundStyle(active ? AnyShapeStyle(.gAccent) : AnyShapeStyle(GColor.textSecondary))
                    .frame(width: 20)
                    .accessibilityHidden(true)
                Text(item.label).font(GFont.subheadline.weight(.medium)).foregroundStyle(GColor.textPrimary).lineLimit(1)
                if let detail = item.detail {
                    Text(detail).font(GFont.footnote).foregroundStyle(GColor.textSecondary).lineLimit(1)
                }
                Spacer(minLength: 8)
                if let shortcut = item.shortcut {
                    Text(shortcut).font(GFont.mono).foregroundStyle(GColor.textDiscret)
                }
            }
            .padding(.horizontal, 10)
            .frame(minHeight: 40)
            .background(active ? GColor.hover : .clear, in: RoundedRectangle(cornerRadius: GRadius.row, style: .continuous))
            .overlay(alignment: .leading) {
                if active { Rectangle().fill(.gAccent).frame(width: 2).padding(.vertical, 8) }
            }
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        // In global coordinates, a row that scrolls under a still pointer does not take the selection.
        .onContinuousHover(coordinateSpace: .global) { phase in
            guard case .active(let location) = phase, location != pointer else { return }
            pointer = location
            activeID = item.id
        }
        .gPointer()
        .accessibilityAddTraits(active ? .isSelected : [])
    }

    private func move(_ offset: Int) {
        guard !ordered.isEmpty else { return }
        let current = ordered.firstIndex { $0.id == activeID } ?? 0
        activeID = ordered[min(max(current + offset, 0), ordered.count - 1)].id
    }

    private func runActive() {
        guard let item = ordered.first(where: { $0.id == activeID }) ?? ordered.first else { return }
        run(item)
    }

    private func run(_ item: GCommandItem) {
        close()
        item.perform()
    }

    private func close() {
        isPresented = false
        query = ""
    }
}
#endif
