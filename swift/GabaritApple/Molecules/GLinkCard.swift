#if canImport(SwiftUI)
import SwiftUI

public struct GLinkCard: View {
    let title: String
    let summary: String
    let site: String
    let image: Image?

    public init(title: String, summary: String = "", site: String, image: Image? = nil) {
        self.title = title
        self.summary = summary
        self.site = site
        self.image = image
    }

    public var body: some View {
        let shape = RoundedRectangle(cornerRadius: 16, style: .continuous)
        VStack(alignment: .leading, spacing: 0) {
            if let image {
                image.resizable().scaledToFill()
                    .frame(width: 260, height: 136)
                    .clipped()
            }
            VStack(alignment: .leading, spacing: 3) {
                Text(title).font(GFont.subheadline.weight(.semibold)).foregroundStyle(.gInk).lineLimit(2)
                if !summary.isEmpty {
                    Text(summary).font(GFont.caption).foregroundStyle(.gInk2).lineLimit(2)
                }
                Text(site).font(GFont.caption2).foregroundStyle(.gInk2).lineLimit(1)
            }
            .padding(.horizontal, 12).padding(.vertical, 9)
            .frame(width: 260, alignment: .leading)
        }
        .clipShape(shape)
        .gCardDepth(shape)
        .overlay { shape.strokeBorder(GColor.hairline, lineWidth: 1) }
    }
}
#endif
