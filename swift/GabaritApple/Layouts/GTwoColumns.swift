#if canImport(SwiftUI)
import SwiftUI

public struct GTwoColumns<Leading: View, Trailing: View>: View {
    let minimum: CGFloat
    let leading: Leading
    let trailing: Trailing
    @State private var width: CGFloat = 0

    public init(minimum: CGFloat = 360, @ViewBuilder leading: () -> Leading, @ViewBuilder trailing: () -> Trailing) {
        self.minimum = minimum
        self.leading = leading()
        self.trailing = trailing()
    }

    public var body: some View {
        let layout = width >= 2 * minimum + 24 ? AnyLayout(HStackLayout(alignment: .top, spacing: 24)) : AnyLayout(VStackLayout(spacing: 28))
        layout {
            VStack(alignment: .leading, spacing: 28) { leading }.frame(maxWidth: .infinity, alignment: .leading)
            VStack(alignment: .leading, spacing: 28) { trailing }.frame(maxWidth: .infinity, alignment: .leading)
        }
        .frame(maxWidth: .infinity)
        .onGeometryChange(for: CGFloat.self) { $0.size.width } action: { width = $0 }
    }
}
#endif
