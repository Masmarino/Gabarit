#if canImport(SwiftUI)
import SwiftUI

public enum GProminentTint: Sendable, Hashable {
    case ink
    case accent
    case danger

    func fill(on ground: GGroundSpec, accent: GAccentTone?) -> Color {
        let light = ground.mode == .light
        switch self {
        case .danger: return Color(light ? GPaletteValues.red700 : GPaletteValues.red400)
        case .ink:
            if let accent { return Color(accent.accent) }
            return Color(light ? GColorValues.primary.light : GColorValues.primary.dark)
        case .accent:
            if let accent { return Color(accent.accent) }
            return Color(GPaletteValues.rust600)
        }
    }
}

/// The text on a prominent control.
struct GOnProminent: ShapeStyle {
    let tint: GProminentTint

    init(_ tint: GProminentTint) { self.tint = tint }

    func resolve(in environment: EnvironmentValues) -> Color.Resolved {
        if tint != .danger, let accent = environment.gAccentTone { return Color(accent.onAccent).resolve(in: environment) }
        if tint == .accent { return Color.white.resolve(in: environment) }
        let onPrimary = GColorValues.onPrimary
        return Color(environment.gResolvedGround.mode == .light ? onPrimary.light : onPrimary.dark).resolve(in: environment)
    }
}

public extension View {
    /// A control's flat face: the tint when it is the one thing to do, a trace of the ink otherwise.
    func gLiquidControl<S: Shape>(in shape: S, prominent: GProminentTint? = nil, hovering: Bool = false,
                                  pressed: Bool = false) -> some View {
        modifier(GFlatControl(shape: shape, prominent: prominent, hovering: hovering, pressed: pressed))
    }

    func gLiquidControl(prominent: GProminentTint? = nil, hovering: Bool = false, pressed: Bool = false) -> some View {
        gLiquidControl(in: GControlShape(), prominent: prominent, hovering: hovering, pressed: pressed)
    }

    /// A field's hollow.
    func gGlassHollow<S: InsettableShape>(in shape: S) -> some View {
        modifier(GFieldHollow(shape: shape))
    }
}

private struct GFlatControl<S: Shape>: ViewModifier {
    let shape: S
    let prominent: GProminentTint?
    let hovering: Bool
    let pressed: Bool
    @Environment(\.gGroundTone) private var tone
    @Environment(\.gResolvedGround) private var ground
    @Environment(\.gAccentTone) private var accent
    @Environment(\.colorSchemeContrast) private var contrast

    func body(content: Content) -> some View {
        content
            .background {
                if let prominent {
                    shape.fill(prominent.fill(on: ground, accent: accent)
                        .opacity(pressed ? GFlatValues.prominentPressed : hovering ? GFlatValues.prominentHovered : 1))
                } else {
                    let ink = Color(tone.ink)
                    shape.fill(ink.opacity(pressed ? GFlatValues.controlPressed : hovering ? GFlatValues.controlHovered : GFlatValues.control))
                    shape.stroke(contrast == .increased ? GColor.border : ink.opacity(GGlassValues.flatLine), lineWidth: 1)
                }
            }
            .animation(GAnimation.hover, value: hovering)
    }
}

/// A button's face in the system's liquid glass.
struct GGlassControl<S: Shape>: ViewModifier {
    let shape: S
    let prominent: GProminentTint?
    let hovering: Bool
    let pressed: Bool
    @Environment(\.gGroundTone) private var tone
    @Environment(\.gResolvedGround) private var ground
    @Environment(\.gAccentTone) private var accent
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    func body(content: Content) -> some View {
        content
            .background {
                ZStack {
                    if let prominent {
                        shape.fill(prominent.fill(on: ground, accent: accent).opacity(GGlassValues.controlProminent))
                    }
                    // White over a prominent tint on a light ground takes the text under 4.5:1.
                    if prominent == nil || ground.mode == .dark {
                        shape.fill(Color.white.opacity(light))
                    }
                }
                .allowsHitTesting(false)
            }
            .glassEffect(.gTinted(tone), in: shape)
            .modifier(GNestedFloat(shape: shape, active: prominent == nil))
            .gContrastRim(shape)
            .scaleEffect(pressed && !reduceMotion ? GGlassValues.controlPressScale : 1)
            .animation(reduceMotion ? nil : GAnimation.bouncy, value: pressed)
            .animation(GAnimation.hover, value: hovering)
    }

    private var light: Double {
        pressed ? GGlassValues.controlPressLight : hovering ? GGlassValues.controlPressLight / 2 : 0
    }
}

private struct GFieldHollow<S: InsettableShape>: ViewModifier {
    let shape: S
    @Environment(\.gGroundTone) private var tone

    func body(content: Content) -> some View {
        content.background {
            ZStack {
                shape.fill(Color(tone.ink).opacity(GFlatValues.hollow))
                shape.strokeBorder(Color(tone.ink).opacity(GGlassValues.flatLine), lineWidth: 1)
            }
            .allowsHitTesting(false)
        }
    }
}
#endif
