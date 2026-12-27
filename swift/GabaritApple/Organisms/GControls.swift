#if canImport(SwiftUI)
import SwiftUI

public extension View {
    /// Gabarit's look for the system's toggles, text fields and buttons.
    func gControls() -> some View {
        toggleStyle(GToggleStyle())
            .textFieldStyle(GTextFieldStyle())
            .buttonStyle(GFormButtonStyle())
    }
}

private struct GFormButtonStyle: ButtonStyle {
    func makeBody(configuration: Configuration) -> some View {
        GFormButton(configuration: configuration)
    }
}

private struct GFormButton: View {
    let configuration: ButtonStyleConfiguration
    @Environment(\.gFormCardRow) private var inCard

    var body: some View {
        if inCard {
            GFormRowButtonStyle().makeBody(configuration: configuration)
        } else {
            GButtonStyle(variant: .secondary).makeBody(configuration: configuration)
        }
    }
}
#endif
