#if canImport(SwiftUI)
import SwiftUI

public struct GBadge: View {
    let title: String
    let systemImage: String?
    let tone: GTone?

    public init(_ title: String, systemImage: String? = nil, tone: GTone? = nil) {
        self.title = title
        self.systemImage = systemImage
        self.tone = tone
    }

    public var body: some View {
        Group {
            if let systemImage { Label(title, systemImage: systemImage) } else { Text(title) }
        }
        .font(GFont.caption2.weight(.semibold))
        .foregroundStyle(tone.map { AnyShapeStyle($0.tintText) } ?? AnyShapeStyle(.gInk2))
        .padding(.horizontal, GSpacing.xs + 2)
        .padding(.vertical, GSpacing.xxs / 2 + 1)
        .background(tone?.tint ?? Color.clear, in: GControlShape())
        // The tint alone would let a bright ground through, under the text.
        .background(GGlassVeil(), in: GControlShape())
        .gLiquidGlass(interactive: false, thin: true)
    }
}

struct GGlassVeil: ShapeStyle {
    func resolve(in environment: EnvironmentValues) -> Color.Resolved {
        environment.gResolvedGround.glassColor(.thick).resolve(in: environment)
    }
}
#endif
