#if canImport(SwiftUI)
import CoreText
import Observation
import SwiftUI

@Observable
final class GReplacedFamilies: @unchecked Sendable {
    static let shared = GReplacedFamilies()

    struct Families: Equatable { let text: String, display: String }

    @ObservationIgnored private let lock = NSLock()
    @ObservationIgnored private var value: Families?

    var families: Families? {
        get {
            access(keyPath: \.families)
            return lock.withLock { value }
        }
        set {
            guard lock.withLock({ value }) != newValue else { return }
            withMutation(keyPath: \.families) { lock.withLock { value = newValue } }
        }
    }
}

public extension GFamily {
    var name: String {
        switch self {
        case .text: GReplacedFamilies.shared.families?.text ?? rawValue
        case .display: GReplacedFamilies.shared.families?.display ?? rawValue
        case .mono: rawValue
        }
    }
}

public enum GFonts {
    @MainActor private static var registered = false

    @MainActor public static func register() {
        guard !registered else { return }
        registered = true
        for file in GFamily.files {
            let name = (file as NSString).deletingPathExtension
            guard let url = Bundle.module.url(forResource: name, withExtension: "ttf", subdirectory: "Fonts") else { continue }
            CTFontManagerRegisterFontsForURL(url as CFURL, .process, nil)
        }
    }
}

public extension GFonts {
    static func setFamilies(text: String, display: String) {
        GReplacedFamilies.shared.families = .init(text: text, display: display)
    }

    static func resetFamilies() { GReplacedFamilies.shared.families = nil }
}
#endif
