#if canImport(SwiftUI)
import SwiftUI

struct GReactionBubble<Glyph: View>: View {
    let highlighted: Bool
    let tailLeading: Bool
    let glyph: Glyph

    init(highlighted: Bool = false, tailLeading: Bool = true, @ViewBuilder glyph: () -> Glyph) {
        self.highlighted = highlighted
        self.tailLeading = tailLeading
        self.glyph = glyph()
    }

    var body: some View {
        let tint = highlighted ? GColor.accent.opacity(0.85) : GColor.surface
        ZStack(alignment: tailLeading ? .bottomLeading : .bottomTrailing) {
            glyph
                .frame(width: 30, height: 30)
                .background(tint, in: Circle())
                .gSurface(Circle())
            GDot(tint, size: 8)
                .gSurface(Circle())
                .offset(x: tailLeading ? -3 : 3, y: 3)
            GDot(tint, size: 4)
                .offset(x: tailLeading ? -7 : 7, y: 8)
        }
    }
}

public struct GReactionStack<Glyph: View>: View {
    let reactions: [String]
    let mine: String?
    let trailing: Bool
    let description: String
    let glyph: (String) -> Glyph

    public init(_ reactions: [String], mine: String?, trailing: Bool, description: String, @ViewBuilder glyph: @escaping (String) -> Glyph) {
        self.reactions = reactions
        self.mine = mine
        self.trailing = trailing
        self.description = description
        self.glyph = glyph
    }

    public var body: some View {
        ZStack {
            ForEach(Array(reactions.prefix(3).enumerated()), id: \.element) { index, reaction in
                GReactionBubble(highlighted: reaction == mine, tailLeading: !trailing) { glyph(reaction) }
                    .offset(x: CGFloat(index) * (trailing ? -22 : 22))
                    .zIndex(Double(-index))
            }
        }
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(description)
        .background(alignment: trailing ? .trailing : .leading) {
            Color.clear.contentShape(Rectangle()).frame(width: 34 + CGFloat(max(0, min(reactions.count, 3) - 1)) * 22, height: 34)
        }
    }
}
#endif
