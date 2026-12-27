from .source import AMBIANCES, ANIMATIONS, HEADER, KINDS, KIND_FIELDS, PALETTE, SPACING_PHONE, TOKENS, resolve
from .tone import ACCENTS, ROLES, TONES, glass_constants


def swift_rgba(value: str) -> str:
    code, opacity, name = resolve(value)
    if name:
        return f"GPaletteValues.{name}" if opacity == 1 else f"GPaletteValues.{name}.opacity({opacity})"
    return f"GRGBA(hex: 0x{code})" if opacity == 1 else f"GRGBA(hex: 0x{code}, alpha: {opacity})"


def swift_common() -> str:
    lines = [f"// {HEADER}", "",
             "public struct GRGBA: Sendable, Hashable {",
             "    public let red: Double, green: Double, blue: Double, alpha: Double", "",
             "    public init(hex: UInt32, alpha: Double = 1) {",
             "        red = Double((hex >> 16) & 0xFF) / 255",
             "        green = Double((hex >> 8) & 0xFF) / 255",
             "        blue = Double(hex & 0xFF) / 255",
             "        self.alpha = alpha",
             "    }", "",
             "    public func opacity(_ alpha: Double) -> GRGBA {",
             "        GRGBA(red: red, green: green, blue: blue, alpha: alpha)",
             "    }", "",
             "    public init(red: Double, green: Double, blue: Double, alpha: Double) {",
             "        (self.red, self.green, self.blue, self.alpha) = (red, green, blue, alpha)",
             "    }",
             "}", "",
             "public struct GColorPair: Sendable, Hashable {",
             "    public let light: GRGBA",
             "    public let dark: GRGBA", "",
             "    public init(light: GRGBA, dark: GRGBA) {",
             "        self.light = light",
             "        self.dark = dark",
             "    }",
             "}", "",
             "public enum GPaletteValues {"]
    lines += [f"    public static let {name} = GRGBA(hex: 0x{code[1:]})" for name, code in PALETTE.items()]
    lines += ["}", "", "public enum GColorValues {"]
    lines += [f"    public static let {name} = GColorPair(light: {swift_rgba(v['light'])}, dark: {swift_rgba(v['dark'])})"
              for name, v in ROLES.items()]
    lines += ["}", "", "public enum GRadius {"]
    lines += [f"    public static let {name}: Double = {value}" for name, value in TOKENS["radius"].items()]
    lines += ["}", "", "public enum GSpacing {"]
    for name, value in TOKENS["spacing"].items():
        if name in SPACING_PHONE:
            lines += ["    #if os(iOS)", f"    public static let {name}: Double = {SPACING_PHONE[name]}", "    #else",
                      f"    public static let {name}: Double = {value}", "    #endif"]
        else:
            lines.append(f"    public static let {name}: Double = {value}")
    lines += ["}", "", "public enum GOpacity {"]
    lines += [f"    public static let {name}: Double = {value}" for name, value in TOKENS["opacity"].items()]
    lines += ["}", "", "public struct GShadowSpec: Sendable, Hashable {",
              "    public let color: GRGBA",
              "    public let radius: Double, x: Double, y: Double",
              "}", "", "public enum GShadowValues {"]
    for name, s in TOKENS["shadows"].items():
        lines.append(f"    public static let {name} = GShadowSpec(color: {swift_rgba(s['color'])}, radius: {s['radius']}, "
                     f"x: {s['x']}, y: {s['y']})")
    lines += ["}", "", "public enum GAnimationCurve: Sendable, Hashable {",
              "    case spring(response: Double, damping: Double)",
              "    case easeInOut(duration: Double)",
              "    case easeOut(duration: Double)",
              "    case linear(duration: Double)",
              "}", "", "public enum GAnimationValues {"]
    for name, a in ANIMATIONS.items():
        curve = (f".spring(response: {a['response']}, damping: {a['damping']})" if a["curve"] == "spring"
                 else f".{a['curve']}(duration: {a['duration']})")
        lines.append(f"    public static let {name} = GAnimationCurve{curve}")
    lines += [f"    public static let pageRise: Double = {ANIMATIONS['page']['rise']}"]
    lines += swift_grounds()
    lines += ["}", "", 
              "public enum GFamily: String, Sendable, CaseIterable {"]
    lines += [f"    case {name} = \"{f['name']}\"" for name, f in TOKENS["families"].items()]
    files = [file for f in TOKENS["families"].values() for file in f["files"].values()]
    lines += ["", "    public static let files = [" + ", ".join(f'"{f}"' for f in files) + "]", "}", "",
              "public enum GWeight: String, Sendable { case regular, medium, semibold }", "",
              "public struct GTextStyle: Sendable, Hashable {",
              "    public let family: GFamily",
              "    public let weight: GWeight",
              "    public let phone: Double",
              "    public let desktop: Double",
              "    public let system: String",
              "}", "", "public enum GTextStyles {"]
    for name, t in TOKENS["text"].items():
        lines.append(f"    public static let {name} = GTextStyle(family: .{t['family']}, weight: .{t['weight']}, "
                     f"phone: {t['phone']}, desktop: {t['desktop']}, system: \"{t['system']}\")")
    lines += ["}", ""]
    return "\n".join(lines)


def swift_apple() -> str:
    lines = [f"// {HEADER}", "#if canImport(SwiftUI)", "import SwiftUI", "",
              "public enum GPalette {"]
    lines += [f"    public static let {name} = Color(GPaletteValues.{name})" for name in PALETTE]
    themable = TOKENS["semantic"]["themable"]
    lines += ["}", "", 
               "public enum GColor {"]
    for name in ROLES:
        if name in themable:
            lines.append(f"    public static var {name}: Color {{ GTheme.current.{name} ?? GColorDefault.{name} }}")
            if name == "surface":
                lines += ["    public static var surfaceOpaque: Color { GTheme.current.surfaceOpaque ?? surface }"]
        else:
            lines.append(f"    public static let {name} = Color(GColorValues.{name})")
    lines += ["}", "", "public enum GColorDefault {"]
    lines += [f"    public static let {name} = Color(GColorValues.{name})" for name in themable]
    lines += ["}", "", 
              "@Observable", "public final class GTheme: @unchecked Sendable {",
              "    public static let current = GTheme()", ""]
    for name in themable:
        lines.append(f"    public var {name}: Color?")
        if name == "surface":
            lines += ["    public var surfaceOpaque: Color?"]
    lines += ["", "    public init() {}", "}", "", 
              "public enum GFont {"]
    for platform, key in (("#if os(macOS)", "desktop"), ("#else", "phone")):
        lines.append(f"    {platform}")
        for name in TOKENS["text"]:
            lines.append(f"    public static var {name}: Font {{ Font(GTextStyles.{name}, size: GTextStyles.{name}.{key}) }}")
    lines += ["    #endif", "}", "", "public enum GAnimation {"]
    lines += [f"    public static let {name} = Animation(GAnimationValues.{name})" for name in ANIMATIONS]
    lines += ["}", "#endif", ""]
    return "\n".join(lines)


def swift_grounds() -> list[str]:
    def light(a: dict) -> str:
        l = a["light"]
        return (f"GGroundLight(color: {swift_rgba(l['color'])}, x: {l['x']}, y: {l['y']}, radius: {l['radius']}, "
                f"strength: {l['strength']})")

    lines = ["}", "", 
             "public enum GGlassValues {"]
    lines += [f"    public static let {name}: Double = {value}" for name, value in glass_constants()]
    lines += ["}", "", 
              "public struct GGlassKindValues: Sendable, Hashable {",
              "    public let " + ", ".join(KIND_FIELDS) + ": Double", "}", "",
              "public enum GGlassKind: String, Sendable, Hashable, CaseIterable {"]
    lines += [f"    case {name}" for name in KINDS]
    lines += ["", "    public var values: GGlassKindValues {", "        switch self {"]
    for name, k in KINDS.items():
        lines.append(f"        case .{name}: GGlassKindValues(" + ", ".join(f"{f}: {k[f]}" for f in KIND_FIELDS) + ")")
    lines += ["        }", "    }", "}", "",
              "public enum GGroundValues {"]
    for name, a in AMBIANCES.items():
        ink = f"{swift_rgba(a['ink'])}" if "ink" in a else "nil"
        shade = f"{swift_rgba(a['shade'])}" if "shade" in a else "nil"
        stops = ", ".join(swift_rgba(stop) for stop in a["stops"])
        lines.append(f"    public static let {name} = GGroundSpec(name: \"{name}\", mode: .{a['mode']}, kind: .{a['kind']}, "
                     f"angle: {a['angle']}, stops: [{stops}], light: {light(a)}, glass: {swift_rgba(a['glass'])}, "
                     f"ink: {ink}, shade: {shade}" + (f", accent: {swift_rgba(a['accent'])}" if "accent" in a else "") + ")")
    lines += ["    public static let all = [" + ", ".join(AMBIANCES) + "]", "}", "",
              "public enum GGroundTones {"]
    for name, t in TONES.items():
        lines.append(f"    public static let {name} = GGroundTone(veil: {t['veil']}, ink: {swift_rgba(t['ink'])}, "
                     f"ink2: {t['ink2']}, ink3: {t['ink3']}, liquid: {t['liquid']}, shade: {swift_rgba(t['shade'])})")
    lines += ["}", "",
              "public struct GAccentTone: Sendable, Hashable {",
              "    public let accent: GRGBA", "    public let accentText: GRGBA", "    public let onAccent: GRGBA",
              "    public let selected: Double", "",
              "    public init(accent: GRGBA, accentText: GRGBA, onAccent: GRGBA, selected: Double) {",
              "        self.accent = accent", "        self.accentText = accentText", "        self.onAccent = onAccent",
              "        self.selected = selected", "    }", "}", "",
               "public enum GAccentTones {"]
    for name, a in ACCENTS.items():
        lines.append(f"    public static let {name} = GAccentTone(accent: {swift_rgba(a['accent'])}, "
                     f"accentText: {swift_rgba(a['accentText'])}, onAccent: {swift_rgba(a['onAccent'])}, "
                     f"selected: {a['selected']})")
    return lines
