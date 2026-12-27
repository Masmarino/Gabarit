#if canImport(SwiftUI)
import SwiftUI

struct GLabeledContentStyle: LabeledContentStyle {
    init() {}

    func makeBody(configuration: Configuration) -> some View {
        HStack(alignment: .center, spacing: 12) {
            configuration.label.font(GFont.body).foregroundStyle(.gInk)
            Spacer(minLength: 12)
            configuration.content
                .gCompactRowButton()
                .font(GFont.body.monospacedDigit())
                .foregroundStyle(.gInk2)
                .multilineTextAlignment(.trailing)
        }
    }
}
#endif
