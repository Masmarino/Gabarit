#if canImport(SwiftUI)
import SwiftUI

extension EnvironmentValues {
    @Entry var gFormCardRow = false
}

extension ContainerValues {
    @Entry var gFormBare = false
}

public extension View {
    /// Takes a row out of its form card: it stands on the page itself.
    func gFormBare() -> some View {
        environment(\.gFormCardRow, false).listRowBackground(Color.clear).containerValue(\.gFormBare, true)
    }
}
#endif
