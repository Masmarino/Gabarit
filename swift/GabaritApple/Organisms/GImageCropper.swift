#if canImport(SwiftUI)
import SwiftUI

public enum GCropShape: Sendable {
    case circle
    case rounded(share: CGFloat)
    case rectangle

    func path(in rect: CGRect) -> Path {
        switch self {
        case .circle: Circle().path(in: rect)
        case let .rounded(share): RoundedRectangle(cornerRadius: rect.width * share, style: .continuous).path(in: rect)
        case .rectangle: Rectangle().path(in: rect)
        }
    }
}

public enum GCropGesture {
    case move(CGSize, frameWidth: CGFloat)
    case zoom(CGFloat, anchor: UnitPoint)
    case step(Bool)
}

public struct GImageCropper: View {
    let image: Image
    let imageSize: CGSize
    let crop: CGRect
    let ratio: CGFloat
    let shape: GCropShape
    let title: String
    let value: String
    let onGesture: (GCropGesture) -> Void
    @State private var lastTranslation: CGSize?
    @State private var lastZoom: CGFloat?

    public init(_ image: Image, imageSize: CGSize, crop: CGRect, ratio: CGFloat, shape: GCropShape, title: String, value: String,
                onGesture: @escaping (GCropGesture) -> Void) {
        self.image = image
        self.imageSize = imageSize
        self.crop = crop
        self.ratio = ratio
        self.shape = shape
        self.title = title
        self.value = value
        self.onGesture = onGesture
    }

    public var body: some View {
        GeometryReader { geometry in
            let frame = Self.frame(in: geometry.size, ratio: ratio)
            let scale = frame.width / crop.width
            ZStack(alignment: .topLeading) {
                image
                    .resizable()
                    .interpolation(.high)
                    .frame(width: imageSize.width * scale, height: imageSize.height * scale)
                    .offset(x: frame.minX - crop.minX * scale, y: frame.minY - crop.minY * scale)
                Path { path in
                    path.addRect(CGRect(origin: .zero, size: geometry.size))
                    path.addPath(shape.path(in: frame))
                }
                .fill(Color.black.opacity(0.62), style: FillStyle(eoFill: true))
                shape.path(in: frame).stroke(Color.white.opacity(0.9), lineWidth: 1.5)
            }
            .frame(width: geometry.size.width, height: geometry.size.height, alignment: .topLeading)
            .clipped()
            .contentShape(Rectangle())
            .gesture(DragGesture(minimumDistance: 0)
                .onChanged { drag in
                    let before = lastTranslation ?? .zero
                    lastTranslation = drag.translation
                    onGesture(.move(CGSize(width: drag.translation.width - before.width, height: drag.translation.height - before.height),
                                    frameWidth: frame.width))
                }
                .onEnded { _ in lastTranslation = nil })
            .simultaneousGesture(MagnifyGesture()
                .onChanged { pinch in
                    let before = lastZoom ?? 1
                    lastZoom = pinch.magnification
                    guard before > 0 else { return }
                    onGesture(.zoom(pinch.magnification / before,
                                    anchor: UnitPoint(x: min(max((pinch.startLocation.x - frame.minX) / frame.width, 0), 1),
                                                      y: min(max((pinch.startLocation.y - frame.minY) / frame.height, 0), 1))))
                }
                .onEnded { _ in lastZoom = nil })
        }
        .background(Color.black)
        .accessibilityElement()
        .accessibilityLabel(title)
        .accessibilityValue(value)
        .accessibilityAdjustableAction { direction in
            switch direction {
            case .increment: onGesture(.step(true))
            case .decrement: onGesture(.step(false))
            @unknown default: break
            }
        }
    }

    static func frame(in size: CGSize, ratio: CGFloat) -> CGRect {
        let margin: CGFloat = 28
        let width = min(max(1, size.width - margin * 2), max(1, size.height - margin * 2) * ratio)
        let height = width / ratio
        return CGRect(x: (size.width - width) / 2, y: (size.height - height) / 2, width: width, height: height)
    }
}
#endif
