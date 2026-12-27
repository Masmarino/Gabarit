#if canImport(SwiftUI)
import SwiftUI

public struct GCodeBlock: View {
    let language: String
    let code: String
    let copyTitle: String
    let copiedTitle: String
    let onCopy: () -> Void
    @State private var copied = false

    public init(_ code: String, language: String, copyTitle: String, copiedTitle: String, onCopy: @escaping () -> Void) {
        self.code = code
        self.language = language
        self.copyTitle = copyTitle
        self.copiedTitle = copiedTitle
        self.onCopy = onCopy
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            HStack {
                Text(language).font(GFont.caption2.weight(.semibold)).foregroundStyle(.gInk2)
                Spacer()
                Button {
                    onCopy()
                    copied = true
                    DispatchQueue.main.asyncAfter(deadline: .now() + 1.2) { copied = false }
                } label: {
                    Label(copied ? copiedTitle : copyTitle, systemImage: copied ? "checkmark" : "doc.on.doc").font(GFont.caption2.weight(.medium))
                }
                .buttonStyle(.plain)
                .foregroundStyle(copied ? .green : GColor.textSecondary)
            }
            .padding(.horizontal, 10).padding(.vertical, 5)
            .background(GColor.hover)
            ScrollView(.horizontal, showsIndicators: false) {
                Text(code)
                    .font(.system(.footnote, design: .monospaced))
                    .foregroundStyle(.gInk)
                    .textSelection(.enabled)
                    .padding(10)
            }
        }
        .background(GColor.background, in: RoundedRectangle(cornerRadius: GRadius.md, style: .continuous))
        .overlay(RoundedRectangle(cornerRadius: GRadius.md, style: .continuous).strokeBorder(GColor.hairline, lineWidth: 1))
    }
}
#endif
