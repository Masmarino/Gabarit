#if canImport(SwiftUI)
import SwiftUI

struct GPageDots: View {
    let count: Int
    let index: Int

    init(count: Int, index: Int) {
        self.count = count
        self.index = index
    }

    var body: some View {
        HStack(spacing: 5) {
            ForEach(0..<count, id: \.self) { dot in
                GDot(dot == index ? GColor.textPrimary : GColor.textDiscret.opacity(0.4), size: 5)
            }
        }
        .accessibilityHidden(true)
    }
}

struct GPageDashes: View {
    let count: Int
    let index: Int
    let description: String

    init(count: Int, index: Int, description: String) {
        self.count = count
        self.index = index
        self.description = description
    }

    var body: some View {
        HStack(spacing: 6) {
            ForEach(0..<count, id: \.self) { page in
                GControlShape()
                    .fill(page == index ? GColor.accent : GColor.track)
                    .frame(width: page == index ? 22 : 8, height: 4)
            }
        }
        .animation(.easeInOut(duration: 0.25), value: index)
        .accessibilityElement()
        .accessibilityLabel(description)
    }
}

public struct GStoryBars: View {
    let count: Int
    let index: Int
    let progress: Double

    public init(count: Int, index: Int, progress: Double) {
        self.count = count
        self.index = index
        self.progress = progress
    }

    public var body: some View {
        HStack(spacing: 4) {
            ForEach(0..<count, id: \.self) { i in
                GeometryReader { geometry in
                    GControlShape().fill(.white.opacity(0.35))
                        .overlay(alignment: .leading) {
                            GControlShape().fill(.white).frame(width: geometry.size.width * (i < index ? 1 : i == index ? progress : 0))
                        }
                }
                .frame(height: 3)
            }
        }
    }
}
#endif
