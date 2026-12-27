#if os(iOS)
import SwiftUI
import UIKit

public struct GPhotoStack<Photo: Identifiable, Card: View, Cover: View>: View {
    let photos: [Photo]
    @Binding var index: Int
    let size: CGSize
    let trailing: Bool
    let title: String
    let onDragging: (Bool) -> Void
    let onOpen: (Photo) -> Void
    let photo: (Photo) -> Card
    let cover: (Photo) -> Cover
    @State private var drag: CGFloat = 0

    private static var tilts: [Double] { [8, -7, 14] }
    private static var spring: Animation { .spring(response: 0.42, dampingFraction: 0.78) }

    public init(_ photos: [Photo], index: Binding<Int>, size: CGSize, trailing: Bool, title: String, onDragging: @escaping (Bool) -> Void = { _ in },
                onOpen: @escaping (Photo) -> Void, @ViewBuilder photo: @escaping (Photo) -> Card, @ViewBuilder cover: @escaping (Photo) -> Cover) {
        self.photos = photos
        _index = index
        self.size = size
        self.trailing = trailing
        self.title = title
        self.onDragging = onDragging
        self.onOpen = onOpen
        self.photo = photo
        self.cover = cover
    }

    private var progress: CGFloat { min(abs(drag) / (size.width * 0.7), 1) }

    private func place(of position: Int) -> Int { (position - index % photos.count + photos.count) % photos.count }

    private func release(_ translation: CGFloat, velocity: CGFloat) {
        onDragging(false)
        let count = photos.count
        let projected = translation + velocity * 0.18
        guard count > 1, abs(projected) > size.width * 0.3 else {
            withAnimation(.spring(response: 0.38, dampingFraction: 0.62)) { drag = 0 }
            return
        }
        UIImpactFeedbackGenerator(style: .soft).impactOccurred()
        withAnimation(Self.spring) {
            index = projected < 0 ? (index + 1) % count : (index - 1 + count) % count
            drag = 0
        }
    }

    public var body: some View {
        let count = photos.count
        let side: CGFloat = trailing ? 1 : -1
        VStack(alignment: trailing ? .trailing : .leading, spacing: 6) {
            ZStack {
                ForEach(Array(photos.enumerated()), id: \.element.id) { position, item in
                    let rank = place(of: position)
                    if rank <= 3 || rank == count - 1 {
                        let top = rank == 0
                        let depth = max(top ? 0 : min(CGFloat(rank), 4) - progress, 0)
                        photo(item)
                            .overlay(alignment: .bottomTrailing) { if top { badge(count) } }
                            .overlay { if top { cover(item) } }
                            .scaleEffect(1 - min(depth, 3) * 0.04)
                            .rotationEffect(.degrees(top ? Double(drag) / 16 : Self.tilt(depth) * Double(side)), anchor: top ? UnitPoint(x: 0.5, y: 1.3) : .center)
                            .offset(x: top ? drag : min(depth, 3) * 9 * side, y: top ? -abs(drag) * 0.06 : min(depth, 3) * 3)
                            .brightness(-0.05 * Double(min(depth, 3)))
                            .opacity(rank > 3 && rank == count - 1 ? 0 : 1)
                            .zIndex(Double(count - rank))
                    }
                }
            }
            .padding(.horizontal, count > 1 ? 30 : 0).padding(.vertical, count > 1 ? 18 : 0)
            .contentShape(Rectangle())
            .onTapGesture { if count > 0, drag == 0 { onOpen(photos[index % count]) } }
            .gesture(GHorizontalPan(onChanged: { x in
                onDragging(true)
                drag = x
            }, onEnded: { x, velocity in
                release(x, velocity: velocity)
            }))
            .accessibilityElement(children: .ignore)
            .accessibilityAddTraits(.isButton)
            .accessibilityLabel(title)
            .accessibilityAdjustableAction { direction in
                guard count > 0 else { return }
                withAnimation(Self.spring) {
                    switch direction {
                    case .increment: index = (index + 1) % count
                    case .decrement: index = (index - 1 + count) % count
                    @unknown default: break
                    }
                }
            }
            if count > 1 {
                GPageDots(count: count, index: index % count).frame(width: size.width)
            }
        }
    }

    private static func tilt(_ depth: CGFloat) -> Double {
        let near = Int(depth.rounded(.down)), far = min(near + 1, 3)
        let angle = { (d: Int) in d == 0 ? 0 : tilts[min(d, 3) - 1] }
        return angle(near) + (angle(far) - angle(near)) * Double(depth - CGFloat(near))
    }

    private func badge(_ count: Int) -> some View {
        GUnreadBadge(count, color: GColor.primary, ink: GColor.onPrimary, size: 26, inset: 8,
                     font: GFont.caption.weight(.bold).monospacedDigit(), capped: false)
            .overlay { GControlShape().strokeBorder(.white, lineWidth: 2) }
            .offset(x: 8, y: 8)
            .accessibilityHidden(true)
    }
}

public extension View {
    func gStackedPhoto(radius: CGFloat = GRadius.glass) -> some View {
        gPictureFrame(radius: radius, line: Color.white.opacity(0.6), width: 2).shadow(color: .black.opacity(0.18), radius: 6, y: 3)
    }
}
#endif
