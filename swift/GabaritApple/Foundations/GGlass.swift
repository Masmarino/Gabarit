#if canImport(SwiftUI)
import SwiftUI

extension GGroundSpec {
    func glassColor(_ density: GGlassDensity) -> Color { Color(glass.opacity(density.opacity(kind))) }
}

public extension EnvironmentValues {
    @Entry var gOnSurface = false
}

public extension View {
    /// The content's surface, denser from `.thin` to `.thick`.
    func gGlass(_ density: GGlassDensity = .regular) -> some View {
        gGlass(density, in: RoundedRectangle(cornerRadius: GRadius.glass, style: .continuous))
    }

    func gGlass<S: InsettableShape>(_ density: GGlassDensity = .regular, in shape: S) -> some View {
        environment(\.gOnSurface, true)
            .contentShape(shape)
            .background { GFlatSurface(shape: shape, density: density) }
    }

    /// What floats over the content. `keepGlass`: the system's liquid glass rather than a flat surface.
    func gLiquidGlass<S: Shape>(in shape: S, interactive: Bool = true, thin: Bool = false, keepGlass: Bool = false) -> some View {
        modifier(GLiquidGlass(shape: shape, interactive: interactive, thin: thin, keepGlass: keepGlass))
    }

    func gLiquidGlass(interactive: Bool = true, thin: Bool = false) -> some View {
        gLiquidGlass(in: GControlShape(), interactive: interactive, thin: thin)
    }
}

private struct GLiquidGlass<S: Shape>: ViewModifier {
    let shape: S
    let interactive: Bool
    let thin: Bool
    let keepGlass: Bool
    @Environment(\.gGroundTone) private var tone

    func body(content: Content) -> some View {
        if keepGlass {
            content
                .glassEffect((thin ? Glass.clear : .gTinted(tone)).interactive(interactive), in: shape)
                .gContrastRim(shape)
        } else {
            content.contentShape(shape).background { GFlatSurface(shape: shape, density: thin ? .regular : .thick) }
        }
    }
}

extension Glass {
    static func gTinted(_ tone: GGroundTone) -> Glass { .regular.tint(Color.white.opacity(tone.liquid * 0.5)) }
}

extension View {
    func gContrastRim<S: Shape>(_ shape: S) -> some View { modifier(GContrastRim(shape: shape)) }
}

private struct GContrastRim<S: Shape>: ViewModifier {
    let shape: S
    @Environment(\.colorSchemeContrast) private var contrast

    func body(content: Content) -> some View {
        content.overlay {
            if contrast == .increased {
                shape.stroke(GColor.border, lineWidth: 1).allowsHitTesting(false).accessibilityHidden(true)
            }
        }
    }
}
#endif
