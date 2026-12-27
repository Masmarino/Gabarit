#if canImport(SwiftUI)
import SwiftUI

public struct GSheetTitle: View {
    let title: String
    let summary: String
    var close: String?
    var back: (() -> Void)?
    let dismiss: () -> Void
    #if os(macOS)
    public static var font: Font { GFont.title }
    #else
    public static var font: Font { GFont.title2 }
    #endif

    public init(title: String, summary: String, close: String? = nil, back: (() -> Void)? = nil,
                dismiss: @escaping () -> Void) {
        self.title = title
        self.summary = summary
        self.close = close
        self.back = back
        self.dismiss = dismiss
    }

    public var body: some View {
        HStack(alignment: .top, spacing: 16) {
            if let back {
                Button(action: back) {
                    GLive { hovering, pressed in
                        Image(systemName: "chevron.left").font(.system(size: 14, weight: .semibold))
                            .foregroundStyle(hovering ? GColor.textPrimary : GColor.textSecondary)
                            .frame(width: 30, height: 30)
                            .background(pressed ? GColor.border.opacity(0.5) : hovering ? GColor.border.opacity(0.3) : GColor.track, in: Circle())
                            .gRaised(Circle(), hovering: hovering, pressed: pressed)
                            .contentShape(Circle())
                    }
                }
                .buttonStyle(GLiveStyle())
                .keyboardShortcut("[", modifiers: .command)
                .help(gText("Back"))
                .accessibilityLabel(gText("Back"))
                .padding(.top, 4)
            }
            VStack(alignment: .leading, spacing: 4) {
                Text(title).font(Self.font).foregroundStyle(.gInk).lineLimit(2)
                    .accessibilityAddTraits(.isHeader)
                Text(summary).font(GFont.callout).foregroundStyle(.gInk2)
                    .fixedSize(horizontal: false, vertical: true)
            }
            Spacer(minLength: 0)
            GCloseButton(title: close, action: dismiss)
        }
        .padding(.horizontal, GFormMetrics.sheetMargin)
        .padding(.top, 22)
        .padding(.bottom, 8)
        .frame(maxWidth: .infinity, alignment: .leading)
    }
}
#endif
