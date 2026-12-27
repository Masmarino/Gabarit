#if canImport(SwiftUI)
import SwiftUI

#if os(iOS)
public struct GIntroduction<Brand: View, Skip: View, Buttons: View, Page: View>: View {
    @Binding private var index: Int
    private let count: Int
    private let description: String
    private let brand: Brand
    private let skip: Skip
    private let buttons: Buttons
    private let page: (Int) -> Page

    public init(index: Binding<Int>, count: Int, description: String, @ViewBuilder brand: () -> Brand, @ViewBuilder skip: () -> Skip,
                @ViewBuilder buttons: () -> Buttons, @ViewBuilder page: @escaping (Int) -> Page) {
        _index = index
        self.count = count
        self.description = description
        self.brand = brand()
        self.skip = skip()
        self.buttons = buttons()
        self.page = page
    }

    public var body: some View {
        VStack(spacing: 0) {
            HStack {
                HStack { brand }
                    .opacity(index == 0 ? 0 : 1)
                    .animation(.easeInOut(duration: 0.2), value: index)
                Spacer()
                skip
            }
            .padding(.horizontal, 20)
            .frame(height: 52)

            TabView(selection: $index) {
                ForEach(0..<count, id: \.self) { page($0).tag($0) }
            }
            .tabViewStyle(.page(indexDisplayMode: .never))

            VStack(spacing: 16) {
                GPageDashes(count: count, index: index, description: description)
                buttons
            }
            .padding(.horizontal, 20)
            .padding(.vertical, 12)
            .frame(maxWidth: 520)
        }
    }
}
#endif

public struct GIntroductionPage<Picture: View>: View {
    private let title: String
    private let text: String
    private let points: [(symbol: String, text: String)]
    private let picture: Picture
    #if os(iOS)
    @Environment(\.verticalSizeClass) private var verticalSize
    @Environment(\.horizontalSizeClass) private var horizontalSize
    private var low: Bool { verticalSize == .compact }
    private var large: Bool { horizontalSize == .regular }
    #else
    private let low = false
    private let large = true
    #endif

    public init(title: String, text: String, points: [(symbol: String, text: String)], @ViewBuilder picture: () -> Picture) {
        self.title = title
        self.text = text
        self.points = points
        self.picture = picture()
    }

    public var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 0) {
                picture
                    .frame(maxWidth: .infinity)
                    .frame(height: low ? 110 : 180)
                    .padding(.bottom, 20)
                Text(title)
                    .font(GFont.title)
                    .foregroundStyle(GColor.textPrimary)
                    .fixedSize(horizontal: false, vertical: true)
                    .padding(.bottom, 10)
                Text(text)
                    .font(GFont.body)
                    .foregroundStyle(GColor.textSecondary)
                    .fixedSize(horizontal: false, vertical: true)
                    .padding(.bottom, 24)
                VStack(spacing: 0) {
                    ForEach(Array(points.enumerated()), id: \.offset) { offset, point in
                        if offset > 0 { Divider().overlay(GColor.hairline) }
                        row(point.symbol, point.text)
                    }
                }
                .gSurface(RoundedRectangle(cornerRadius: GRadius.md, style: .continuous))
            }
            .padding(.horizontal, 20)
            .padding(.top, 8)
            .padding(.bottom, 16)
            .frame(maxWidth: 520)
            .frame(maxWidth: .infinity)
        }
        .scrollBounceBehavior(.basedOnSize)
        .defaultScrollAnchor(large ? .center : .top, for: .alignment)
    }

    private func row(_ symbol: String, _ line: String) -> some View {
        HStack(spacing: 12) {
            Image(systemName: symbol)
                .font(.system(size: 15, weight: .medium))
                .foregroundStyle(.gAccentText)
                .frame(width: 24)
                .accessibilityHidden(true)
            Text(line)
                .font(GFont.callout)
                .foregroundStyle(GColor.textPrimary)
                .fixedSize(horizontal: false, vertical: true)
            Spacer(minLength: 0)
        }
        .padding(.horizontal, 14)
        .padding(.vertical, 11)
    }
}
#endif
