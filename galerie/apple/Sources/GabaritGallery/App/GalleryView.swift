import AppKit
import GabaritApple
import SwiftUI

struct GalleryView: View {
    @Bindable var settings: GallerySettings
    @State private var query = ""

    var body: some View {
        HStack(spacing: 0) {
            GallerySidebar(selection: $settings.selection, query: $query)
                .frame(width: 270)
            GDivider(.vertical)
            VStack(spacing: 0) {
                GalleryControls(settings: settings)
                GDivider()
                GalleryPage(entry: settings.entry)
                    .id(settings.selection)
                    .dynamicTypeSize(settings.largeText ? .xxxLarge : .large)
            }
        }
        .gGround(settings.ground)
        .onChange(of: settings.ground.mode, initial: true) { _, mode in
            NSApplication.shared.appearance = NSAppearance(named: mode == .dark ? .darkAqua : .aqua)
        }
    }
}

private struct GallerySidebar: View {
    @Binding var selection: String
    @Binding var query: String

    var body: some View {
        VStack(spacing: 0) {
            GSearchField(text: $query, prompt: "Search a component").padding(12)
            ScrollViewReader { scroll in
                list.onAppear { scroll.scrollTo(selection, anchor: .center) }
            }
        }
    }

    private var list: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 2) {
                ForEach(GalleryLevel.allCases, id: \.self) { level in
                    let entries = GalleryEntry.all.filter { $0.level == level && $0.matches(query) }
                    if !entries.isEmpty {
                        GSidebarCaption(level.rawValue).padding(.top, 12)
                        ForEach(entries) { row($0) }
                    }
                }
            }
            .padding(.horizontal, 12).padding(.bottom, 16)
        }
    }

    private func row(_ entry: GalleryEntry) -> some View {
        Button { selection = entry.name } label: {
            GSidebarRow(title: entry.name, symbol: entry.view == nil ? "iphone" : "square.on.circle", selected: entry.names.contains(selection))
        }
        .buttonStyle(GLiveStyle())
    }
}

private struct GalleryControls: View {
    @Bindable var settings: GallerySettings

    var body: some View {
        HStack(spacing: 16) {
            GSegmentedControl("Appearance", selection: $settings.appearance, options: GalleryAppearance.allCases.map { ($0, $0.rawValue) })
                .disabled(settings.ambiance != GallerySettings.ownGround)
            GPicker("", selection: $settings.ambiance,
                    options: [(GallerySettings.ownGround, "Gabarit's ground")] + GallerySettings.ambiances.map { ($0.name, $0.name) })
                .accessibilityLabel("Ground")
            GSegmentedControl("Text size", selection: $settings.largeText, options: [(false, "Normal text"), (true, "Large text")])
            Spacer(minLength: 0)
        }
        .padding(.horizontal, 20)
        .frame(height: 56)
    }
}

private struct GalleryPage: View {
    let entry: GalleryEntry?

    var body: some View {
        if let entry {
            ScrollView {
                VStack(alignment: .leading, spacing: 28) {
                    GPageTitle(title: entry.name, summary: summary(of: entry))
                    if let view = entry.view {
                        view()
                    } else {
                        Text("iPhone and iPad only").font(GFont.body).foregroundStyle(.gInk2)
                    }
                }
                .padding(28)
                .frame(maxWidth: .infinity, alignment: .topLeading)
            }
        } else {
            GEmptyState(systemImage: "magnifyingglass", title: "No such component", message: "Choose one in the list.")
        }
    }

    private func summary(of entry: GalleryEntry) -> String {
        entry.others.isEmpty ? entry.level.rawValue : "\(entry.level.rawValue) · with \(entry.others.joined(separator: ", "))"
    }
}
