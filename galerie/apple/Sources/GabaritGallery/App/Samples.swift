import AppKit
import GabaritApple
import SwiftUI

@MainActor
enum Samples {
    static let picture = Image(nsImage: NSImage(size: NSSize(width: 600, height: 400), flipped: false) { rect in
        NSGradient(colors: [.systemOrange, .systemPink, .systemIndigo])?.draw(in: rect, angle: 40)
        return true
    })
    static let levels: [UInt8] = (0..<60).map { index in
        let wave = 1 + sin(Double(index) * 0.7)
        let envelope = 0.6 + 0.4 * cos(Double(index) * 0.23)
        return UInt8(60 + 90 * wave * envelope)
    }
    static let bars: [Double] = (0..<28).map { 0.5 + 0.5 * sin(Double($0) * 0.8) }
    static let people = ["Alice", "Bruno", "Chloe", "David", "Emma"]
    static let long = "A longer text, on several lines, shows how the component wraps, and how much room it leaves around its words."

    static func hue(_ name: String) -> Color {
        let hues: [Color] = [.orange, .teal, .pink, .blue, .purple]
        return hues[(people.firstIndex(of: name) ?? 0) % hues.count]
    }

    static func avatar(_ name: String, size: CGFloat = 36) -> GAvatar { GAvatar(name: name, color: hue(name), size: size) }
}

/// A dark patch for the components that lie over a picture or a call.
struct OverMedia<Content: View>: View {
    @ViewBuilder let content: Content

    var body: some View {
        content
            .padding(20)
            .background(LinearGradient(colors: [.indigo, .black], startPoint: .topLeading, endPoint: .bottomTrailing),
                        in: RoundedRectangle(cornerRadius: GRadius.lg, style: .continuous))
    }
}
