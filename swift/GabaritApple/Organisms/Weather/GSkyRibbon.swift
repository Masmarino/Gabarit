#if canImport(SwiftUI)
import GabaritCommon
import SwiftUI

/// The sky hour after hour, or part after part: a segment for each symbol.
public struct GSkyRibbon: View {
    let symbols: [String]
    let height: Double

    public init(_ symbols: [String], height: Double) {
        self.symbols = symbols
        self.height = height
    }

    public var body: some View {
        HStack(spacing: 2) {
            ForEach(symbols.indices, id: \.self) { Color(GSky(symbol: symbols[$0]).band) }
        }
        .frame(height: height)
        .clipShape(.capsule)
        .accessibilityHidden(true)
    }
}

/// The sky at the top of a page, fading into its ground. Laid behind the page, up to the edge of the screen.
public struct GSkyGround: View {
    let symbol: String

    public init(_ symbol: String) { self.symbol = symbol }

    public var body: some View {
        let wash = Color(GSky(symbol: symbol).wash)
        LinearGradient(colors: [wash, wash.opacity(0)], startPoint: .top, endPoint: .bottom)
            .frame(height: 420)
            .ignoresSafeArea()
            .allowsHitTesting(false)
            .accessibilityHidden(true)
    }
}
#endif
