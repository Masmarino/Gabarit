import Foundation

/// Compares the public components of the library's sources with the gallery's entries.
@MainActor
enum GalleryCheck {
    /// Public types a component takes as a parameter: they have nothing to show.
    private static let parameters: Set<String> = [
        "GPagePaint", "GTheme", "GAttachEntry", "GCommandItem", "GCommandGroup",
        "GCommandPaletteToggle", "GDisclosureTexts", "GFormTitle", "GSuggestionAction",
        "GToast", "GUnsavedTexts",
    ]

    /// Values the gallery shows although they are no components.
    private static let values: Set<String> = ["GFont", "GTone"]

    static func run() -> Bool {
        let components = publicComponents()
        guard !components.isEmpty else {
            print("The library's sources were not found.")
            return false
        }
        let shown = Set(GalleryEntry.all.flatMap(\.names))
        let missing = components.subtracting(parameters).subtracting(shown).sorted()
        let unknown = shown.subtracting(components).subtracting(values).sorted()
        print("\(components.count) public components, \(GalleryEntry.all.count) entries.")
        missing.forEach { print("Missing from the gallery: \($0)") }
        unknown.forEach { print("Not in the library: \($0)") }
        return missing.isEmpty && unknown.isEmpty
    }

    private static func publicComponents() -> Set<String> {
        let sources = URL(fileURLWithPath: #filePath).appending(path: "../../../../../../swift/GabaritApple").standardizedFileURL
        let files = FileManager.default.enumerator(at: sources, includingPropertiesForKeys: nil)?.compactMap { $0 as? URL } ?? []
        return files.filter { $0.pathExtension == "swift" }.reduce(into: []) { names, file in
            guard let text = try? String(contentsOf: file, encoding: .utf8) else { return }
            names.formUnion(components(in: text))
        }
    }

    /// The public structures and classes, and the modifiers of the public extensions of `View`.
    private static func components(in text: String) -> [String] {
        var names = text.matches(of: /(?m)^public (?:struct|final class) (G\w+)/).map { String($0.1) }
        for block in text.matches(of: /(?ms)^public extension View \{\n(.*?)^\}/) {
            names += String(block.1).matches(of: /(?m)^    (?:@ViewBuilder )?func (g\w+)/).map { String($0.1) }
        }
        return names
    }
}
