#if os(iOS)
import SwiftUI

/// The pictures of a set, small, under the one shown large. The current one stays in the middle.
public struct GThumbnailStrip<Item: Identifiable, Picture: View>: View where Item.ID: Sendable {
    let items: [Item]
    @Binding var current: Item.ID?
    let title: (Int) -> String
    let picture: (Item) -> Picture
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    private static var side: CGFloat { 48 }
    private static var radius: CGFloat { 10 }

    /// `title`: what is read aloud for the picture of that rank (from 1).
    public init(_ items: [Item], current: Binding<Item.ID?>, title: @escaping (Int) -> String, @ViewBuilder picture: @escaping (Item) -> Picture) {
        self.items = items
        _current = current
        self.title = title
        self.picture = picture
    }

    public var body: some View {
        ScrollViewReader { reader in
            ScrollView(.horizontal) {
                HStack(spacing: 8) {
                    ForEach(Array(items.enumerated()), id: \.element.id) { rank, item in
                        thumbnail(item, title: title(rank + 1))
                    }
                }
                .padding(.horizontal, 16).padding(.vertical, 2)
            }
            .scrollIndicators(.hidden)
            .scrollBounceBehavior(.basedOnSize, axes: .horizontal)
            .defaultScrollAnchor(.center, for: .alignment)
            .fixedSize(horizontal: false, vertical: true)
            .onAppear { reader.scrollTo(current, anchor: .center) }
            .onChange(of: current) { _, id in
                withAnimation(reduceMotion ? nil : .snappy) { reader.scrollTo(id, anchor: .center) }
            }
        }
    }

    private func thumbnail(_ item: Item, title: String) -> some View {
        let isCurrent = item.id == current
        return Button {
            withAnimation(reduceMotion ? nil : .snappy) { current = item.id }
        } label: {
            picture(item)
                .frame(width: Self.side, height: Self.side)
                .gPictureFrame(radius: Self.radius, line: Color.white.opacity(isCurrent ? 0.95 : 0), width: 2)
                .opacity(isCurrent ? 1 : 0.5)
                .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .accessibilityLabel(title)
        .accessibilityAddTraits(isCurrent ? .isSelected : [])
    }
}
#endif
