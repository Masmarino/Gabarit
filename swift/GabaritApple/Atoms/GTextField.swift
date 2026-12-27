#if canImport(SwiftUI)
import SwiftUI

public struct GTextFieldStyle: TextFieldStyle {
    var bare: Bool

    public init() { bare = false }
    init(bare: Bool) { self.bare = bare }

    // swiftlint:disable:next identifier_name
    public func _body(configuration: TextField<Self._Label>) -> some View {
        configuration.textFieldStyle(.plain).modifier(GFieldFrame(bare: bare))
    }
}

public struct GFieldFrame: ViewModifier {
    var isBare: Bool
    var multiline: Bool
    @FocusState private var focused: Bool
    @State private var hovering = false
    @Environment(\.isEnabled) private var isEnabled
    @Environment(\.colorSchemeContrast) private var contrast
    @Environment(\.gPointerPreview) private var preview

    public nonisolated init(bare: Bool = false, multiline: Bool = false) {
        isBare = bare
        self.multiline = multiline
    }

    public func body(content: Content) -> some View {
        if isBare { bare(content) } else { framed(content) }
    }

    private func bare(_ content: Content) -> some View {
        content
            .font(GFont.body)
            .frame(maxWidth: .infinity, minHeight: GControlMetrics.height - 16, alignment: .leading)
            .opacity(isEnabled ? 1 : GOpacity.disabled)
    }

    private func framed(_ content: Content) -> some View {
        let shape = multiline ? AnyInsettableShape(RoundedRectangle(cornerRadius: GRadius.row, style: .continuous)) : AnyInsettableShape(GControlShape())
        let rim: AnyShapeStyle = focused ? AnyShapeStyle(.gFocusRing) : contrast == .increased ? AnyShapeStyle(.gInk)
            : AnyShapeStyle(hovering || preview != nil ? GColor.border.opacity(0.35) : Color.clear)
        return content
            .font(GFont.body)
            .focused($focused)
            .padding(.horizontal, multiline ? 12 : 14)
            .padding(.vertical, 6)
            .frame(minHeight: GControlMetrics.height)
            // The whole box takes the focus, not only the line of text.
            .background { shape.fill(Color.clear).contentShape(shape).onTapGesture { focused = true } }
            .gGlassHollow(in: shape)
            .overlay { shape.strokeBorder(rim, lineWidth: focused ? 1.5 : 1).allowsHitTesting(false) }
            .onHover { hovering = $0 }
            .opacity(isEnabled ? 1 : GOpacity.disabled)
            .animation(GAnimation.hover, value: focused)
    }
}

struct AnyInsettableShape: InsettableShape {
    private let path: @Sendable (CGRect) -> Path
    private let inset: @Sendable (CGFloat) -> AnyInsettableShape

    init<S: InsettableShape>(_ shape: S) {
        path = { shape.path(in: $0) }
        inset = { AnyInsettableShape(shape.inset(by: $0)) }
    }

    func path(in rect: CGRect) -> Path { path(rect) }
    func inset(by amount: CGFloat) -> AnyInsettableShape { inset(amount) }
}

public struct GTextField: View {
    let title: String
    @Binding var text: String
    var prompt: String?
    var axis: Axis

    public init(_ title: String, text: Binding<String>, prompt: String? = nil, axis: Axis = .horizontal) {
        self.title = title
        _text = text
        self.prompt = prompt
        self.axis = axis
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: 6) {
            Text(title).font(GFont.caption.weight(.semibold)).foregroundStyle(GColor.textSecondary)
                .accessibilityHidden(true)
            TextField(title, text: $text, prompt: Text(prompt ?? "").foregroundStyle(GColor.textDiscret), axis: axis)
                .labelsHidden()
                .textFieldStyle(.plain)
                .modifier(GFieldFrame(multiline: axis == .vertical))
        }
        .padding(.vertical, 2)
    }
}

public extension View {
    func gEditorFrame() -> some View {
        modifier(GFieldFrame(multiline: true))
    }

    func gFieldBox() -> some View {
        textFieldStyle(.plain)
            .gGlassHollow(in: GControlShape())
    }
}
#endif
