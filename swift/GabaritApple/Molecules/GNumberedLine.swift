#if canImport(SwiftUI)
import SwiftUI

public struct GNumberedLine: View {
    let number: String
    let text: String

    public init(_ number: String, text: String) {
        self.number = number
        self.text = text
    }

    public var body: some View {
        HStack(alignment: .firstTextBaseline, spacing: 10) {
            if !number.isEmpty {
                Text(number).font(GFont.caption.weight(.bold).monospacedDigit()).foregroundStyle(.gAccentText)
                    .frame(width: 22, height: 22)
                    .background(GColor.accent.opacity(0.12), in: Circle())
                    .alignmentGuide(.firstTextBaseline) { $0[VerticalAlignment.center] + 4 }
            }
            Text(text).font(GFont.body).foregroundStyle(.gInk).fixedSize(horizontal: false, vertical: true)
            Spacer(minLength: 0)
        }
    }
}
#endif
