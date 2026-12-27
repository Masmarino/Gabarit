#if canImport(SwiftUI)
import SwiftUI

public struct GSelectableTile<Drawing: View>: View {
    let title: String
    let isSelected: Bool
    let ratio: CGFloat
    let action: () -> Void
    let drawing: Drawing

    public init(_ title: String, isSelected: Bool, ratio: CGFloat = 1, action: @escaping () -> Void, @ViewBuilder drawing: () -> Drawing) {
        self.title = title
        self.isSelected = isSelected
        self.ratio = ratio
        self.action = action
        self.drawing = drawing()
    }

    public var body: some View {
        let shape = RoundedRectangle(cornerRadius: 14, style: .continuous)
        Button(action: action) {
            VStack(spacing: 6) {
                Color.clear
                    .aspectRatio(ratio, contentMode: .fit)
                    .overlay { drawing }
                    .clipShape(shape)
                    .overlay { shape.strokeBorder(isSelected ? GColor.accent : GColor.hairline, lineWidth: isSelected ? 2.5 : 1) }
                Text(title).font(GFont.caption).foregroundStyle(isSelected ? GColor.textPrimary : GColor.textSecondary).lineLimit(1)
            }
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .accessibilityLabel(title)
        .accessibilityAddTraits(isSelected ? .isSelected : [])
    }
}

public struct GSelectableLabel: View {
    let title: String
    let isSelected: Bool
    let font: Font
    let action: () -> Void

    public init(_ title: String, isSelected: Bool, font: Font = GFont.callout, action: @escaping () -> Void) {
        self.title = title
        self.isSelected = isSelected
        self.font = font
        self.action = action
    }

    public var body: some View {
        let shape = RoundedRectangle(cornerRadius: 12, style: .continuous)
        Button(action: action) {
            Text(title).font(font).foregroundStyle(isSelected ? GColor.textPrimary : GColor.textSecondary).lineLimit(1)
                .frame(maxWidth: .infinity).frame(height: 48)
                .background(isSelected ? GColor.accent.opacity(0.1) : GColor.track.opacity(0.5), in: shape)
                .overlay { shape.strokeBorder(isSelected ? GColor.accent : GColor.hairline, lineWidth: isSelected ? 2.5 : 1) }
                .contentShape(shape)
        }
        .buttonStyle(.plain)
        .accessibilityAddTraits(isSelected ? .isSelected : [])
    }
}

public struct GNoneTile: View {
    public init() {}

    public var body: some View {
        GSymbolFill("circle.slash", font: .system(size: 20), ink: GColor.textDiscret, ground: GColor.track.opacity(0.5))
    }
}

public struct GTileGrid<Content: View>: View {
    let minimum: CGFloat
    let content: Content

    public init(minimum: CGFloat = 96, @ViewBuilder content: () -> Content) {
        self.minimum = minimum
        self.content = content()
    }

    public var body: some View {
        LazyVGrid(columns: [GridItem(.adaptive(minimum: minimum), spacing: 12, alignment: .top)], spacing: 14) { content }
    }
}
#endif
