import GabaritApple
import SwiftUI

enum GalleryLevel: String, CaseIterable {
    case foundations = "Foundations"
    case atoms = "Atoms"
    case molecules = "Molecules"
    case organisms = "Organisms"
    case layouts = "Layouts"
    case pages = "Pages"
}

@MainActor
struct GalleryEntry: Identifiable {
    let name: String
    let level: GalleryLevel
    /// Other public names shown by the same entry; the search and the check read them.
    let others: [String]
    let view: (@MainActor () -> AnyView)?

    nonisolated var id: String { name }

    init<V: View>(_ name: String, _ level: GalleryLevel, others: [String] = [], @ViewBuilder view: @escaping @MainActor () -> V) {
        self.name = name
        self.level = level
        self.others = others
        self.view = { AnyView(view()) }
    }

    private init(phoneOnly name: String, _ level: GalleryLevel, others: [String]) {
        self.name = name
        self.level = level
        self.others = others
        view = nil
    }

    static func phoneOnly(_ name: String, _ level: GalleryLevel, others: [String] = []) -> GalleryEntry {
        GalleryEntry(phoneOnly: name, level, others: others)
    }

    var names: [String] { [name] + others }

    func matches(_ query: String) -> Bool {
        query.isEmpty || names.contains { $0.localizedCaseInsensitiveContains(query) }
    }

    static let all: [GalleryEntry] = [
        foundations, atoms + mediaAtoms, molecules + messageMolecules + mediaMolecules, organisms, layouts, pages,
    ].flatMap { $0.sorted { $0.name.localizedCaseInsensitiveCompare($1.name) == .orderedAscending } }
}

struct Variant<Content: View>: View {
    let title: String
    let content: Content

    init(_ title: String, @ViewBuilder content: @MainActor () -> Content) {
        self.title = title
        self.content = content()
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            Text(title).font(GFont.callout.weight(.semibold)).foregroundStyle(.gInk2)
            content
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }
}

/// Holds the value a component binds to, so that it answers to clicks and typing.
struct Live<Value, Content: View>: View {
    @State private var value: Value
    private let content: @MainActor (Binding<Value>) -> Content

    init(_ value: Value, @ViewBuilder content: @escaping @MainActor (Binding<Value>) -> Content) {
        _value = State(initialValue: value)
        self.content = content
    }

    var body: some View { content($value) }
}

/// The states a pointer gives a control, side by side.
struct PointerStates<Control: View>: View {
    @ViewBuilder let control: @MainActor () -> Control

    var body: some View {
        HStack(spacing: 24) {
            state("Rest") { control() }
            state("Hover") { control().environment(\.gPointerPreview, .hover) }
            state("Pressed") { control().environment(\.gPointerPreview, .pressed) }
            state("Disabled") { control().disabled(true) }
        }
    }

    private func state<V: View>(_ name: String, @ViewBuilder view: () -> V) -> some View {
        VStack(spacing: 8) {
            view()
            Text(name).font(GFont.caption).foregroundStyle(.gInk3)
        }
    }
}
