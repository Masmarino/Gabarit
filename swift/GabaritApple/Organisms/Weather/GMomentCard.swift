#if canImport(SwiftUI)
import GabaritCommon
import SwiftUI

/// A part of the day on the colour of its weather. Choosing it shows its hours.
public struct GMomentCard: View {
    let name: String
    let value: String
    let symbol: String
    let note: String
    let chosen: Bool
    let action: () -> Void
    @ScaledMetric(relativeTo: .title) private var drawing: Double = 38

    public init(_ name: String, value: String, symbol: String, note: String, chosen: Bool, action: @escaping () -> Void) {
        self.name = name
        self.value = value
        self.symbol = symbol
        self.note = note
        self.chosen = chosen
        self.action = action
    }

    public var body: some View {
        let shape = RoundedRectangle(cornerRadius: GRadius.lg, style: .continuous)
        Button(action: action) {
            VStack(alignment: .leading, spacing: 4) {
                Text(name).font(Font(GTextStyles.headline, size: 15))
                HStack {
                    Text(value).font(Font(GTextStyles.display, size: 36)).fixedSize()
                    Spacer(minLength: 4)
                    GWeatherSymbol(symbol).font(.system(size: drawing)).frame(height: drawing * 1.2)
                }
                Text(note).font(GFont.subheadline)
            }
            .multilineTextAlignment(.leading)
            .lineLimit(2)
            .minimumScaleFactor(0.7)
            .foregroundStyle(GColor.textPrimary)
            .padding(14)
            .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .leading)
            .background(Color(GWeatherTone(symbol: symbol).ground), in: shape)
            .overlay { if chosen { shape.strokeBorder(GColor.accentText, lineWidth: 2) } }
            .contentShape(shape)
        }
        .buttonStyle(GPressStyle())
        .accessibilityElement(children: .ignore)
        .accessibilityLabel("\(name), \(value), \(note)")
        .accessibilityAddTraits(chosen ? [.isButton, .isSelected] : .isButton)
    }
}
#endif
