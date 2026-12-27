#if canImport(SwiftUI)
import SwiftUI

public struct GEmptyState: View {
    let systemImage: String
    let title: String
    let message: String
    let actionTitle: String?
    let actionSystemImage: String?
    let action: (() -> Void)?
    @ScaledMetric(relativeTo: .title3) private var glyph: CGFloat = 32
    @ScaledMetric(relativeTo: .title3) private var square: CGFloat = 80

    public init(systemImage: String, title: String, message: String, actionTitle: String? = nil,
                actionSystemImage: String? = nil, action: (() -> Void)? = nil) {
        self.systemImage = systemImage
        self.title = title
        self.message = message
        self.actionTitle = actionTitle
        self.actionSystemImage = actionSystemImage
        self.action = action
    }

    public var body: some View {
        VStack(spacing: GSpacing.xl) {
            Image(systemName: systemImage)
                .font(.system(size: glyph, weight: .light))
                .foregroundStyle(GColor.textSecondary)
                .frame(width: square, height: square)
                .gSurface(RoundedRectangle(cornerRadius: GRadius.row, style: .continuous))
                .accessibilityHidden(true)
            VStack(spacing: GSpacing.xs) {
                Text(title).font(GFont.title3).foregroundStyle(GColor.textPrimary)
                    .accessibilityAddTraits(.isHeader)
                Text(message).font(GFont.subheadline).foregroundStyle(GColor.textSecondary)
                    .multilineTextAlignment(.center)
                    .frame(maxWidth: 320)
            }
            if let actionTitle, let action {
                Button(action: action) {
                    if let actionSystemImage { Label(actionTitle, systemImage: actionSystemImage) } else { Text(actionTitle) }
                }
                .buttonStyle(GButtonStyle(variant: .primary))
            }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
    }
}
#endif
