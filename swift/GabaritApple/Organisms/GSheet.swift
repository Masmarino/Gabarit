#if canImport(SwiftUI)
import SwiftUI

public enum GSheetMaterial: Sendable, Hashable {
    case thick
    case ground
}

public extension EnvironmentValues {
    @Entry var gSheetMaterial = GSheetMaterial.thick
}

public extension View {
    func gSheetGround() -> some View { modifier(GSheetGroundModifier()) }
}

public struct GSheetGround: View {
    @Environment(\.gResolvedGround) private var spec
    @Environment(\.accessibilityReduceTransparency) private var reduceTransparency
    private let material: GSheetMaterial

    public init(_ material: GSheetMaterial = .thick) {
        self.material = material
    }

    public var body: some View {
        ZStack {
            GGroundPaint(spec: spec)
            if material == .thick { Color(spec.glass.opacity(reduceTransparency ? GGlassValues.reduced : GGlassDensity.thick.opacity(spec.kind))) }
        }
        .ignoresSafeArea()
        .allowsHitTesting(false)
        .accessibilityHidden(true)
    }
}

private struct GSheetGroundModifier: ViewModifier {
    @Environment(\.gSheetMaterial) private var material
    @Environment(\.gResolvedGround) private var spec

    func body(content: Content) -> some View {
        content
            .environment(\.gGroundPainted, true)
            .environment(\.gOnSurface, material == .thick)
            #if os(iOS)
            .presentationBackground { GSheetGround(material).environment(\.gGround, spec) }
            #else
            .background { GSheetGround(material).environment(\.gGround, spec) }
            #endif
    }
}

public struct GSheetStack<Content: View>: View {
    @ViewBuilder let content: Content

    public init(@ViewBuilder content: () -> Content) {
        self.content = content()
    }

    public var body: some View {
        #if os(iOS)
        NavigationStack { content }
            .gSheetGround()
            .environment(\.gInSheet, true)
        #else
        content.gSheetGround().environment(\.gInSheet, true)
        #endif
    }
}

public extension View {
    func gSheet(title: String, summary: String, close: String? = nil, confirm: Bool = false,
                onClose: (() -> Void)? = nil, back: (() -> Void)? = nil) -> some View {
        modifier(GSheetChrome(title: title, summary: summary, close: close ?? gText("Cancel"),
                              confirm: confirm, onClose: onClose, back: back))
    }

    func gSheetPage(title: String, summary: String) -> some View {
        #if os(iOS)
        modifier(GSheetPageChrome(title: title, summary: summary))
        #else
        modifier(GSheetAppearance()).navigationTitle(title)
        #endif
    }
}

private struct GSheetAppearance: ViewModifier {
    @Environment(\.colorScheme) private var colorScheme

    func body(content: Content) -> some View {
        content.preferredColorScheme(colorScheme)
    }
}

#if os(iOS)
private struct GSheetPageChrome: ViewModifier {
    let title: String
    let summary: String

    func body(content: Content) -> some View {
        content
            .environment(\.gFormTitle, GFormTitle(title: title, summary: summary))
            .navigationTitle(title)
            .navigationBarTitleDisplayMode(.inline)
            .gFrameToolbar()
            .toolbar { ToolbarItem(placement: .principal) { Color.clear.frame(width: 1, height: 1) } }
            .modifier(GSheetAppearance())
            .environment(\.gInSheet, true)
    }
}
#endif

private struct GSheetChrome: ViewModifier {
    let title: String
    let summary: String
    let close: String
    let confirm: Bool
    var onClose: (() -> Void)?
    var back: (() -> Void)?
    @Environment(\.dismiss) private var dismiss

    private func finish() {
        onClose?()
        dismiss()
    }

    func body(content: Content) -> some View {
        VStack(spacing: 0) {
            GSheetTitle(title: title, summary: summary, close: close, back: back) { finish() }
            content.environment(\.gFormTitle, nil).frame(maxHeight: .infinity)
        }
        .gSheetGround()
        #if os(iOS)
        .toolbar(.hidden, for: .navigationBar)
        #endif
        .modifier(GSheetAppearance())
        .environment(\.gInSheet, true)
    }
}
#endif
