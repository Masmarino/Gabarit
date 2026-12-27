#if canImport(SwiftUI)
import Foundation

func gText(_ key: String.LocalizationValue) -> String {
    String(localized: key, bundle: .module)
}
#endif
