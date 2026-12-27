import math

from .source import (
    AMBIANCES, ANIMATIONS, GLYPHS, HEADER, KINDS, KIND_FIELDS, PALETTE, PLEX_LINE, SPACING_PHONE, SYMBOLS, TOKENS,
    resolve,
)
from .tone import ACCENTS, ROLES, TONES, glass_constants

WEIGHTS = {"regular": "Normal", "medium": "Medium", "semibold": "SemiBold"}


def kotlin_color(value: str) -> str:
    code, opacity, name = resolve(value)
    base = f"GPalette.{name}" if name else f"Color(0xFF{code})"
    return base if opacity == 1 else f"{base}.copy(alpha = {opacity}f)"


def kotlin() -> str:
    lines = [f"// {HEADER}", "package com.masmarino.gabarit", "",
             "import androidx.compose.runtime.Immutable",
             "import androidx.compose.ui.graphics.Color",
             "import androidx.compose.ui.unit.dp", "",
              "object GPalette {"]
    lines += [f"    val {name} = Color(0xFF{code[1:]})" for name, code in PALETTE.items()]
    lines += ["}", "", "@Immutable", "data class GColors("]
    lines += [f"    val {name}: Color," for name in ROLES]
    lines += [")", ""]
    for theme, key in (("Light", "light"), ("Dark", "dark")):
        lines.append(f"val G{theme}Colors = GColors(")
        lines += [f"    {name} = {kotlin_color(v[key])}," for name, v in ROLES.items()]
        lines += [")", ""]
    lines += ["object GRadius {"] + [f"    val {n} = {v}.dp" for n, v in TOKENS["radius"].items()] + ["}", ""]
    lines += [ "object GSpacing {"]
    lines += [f"    val {n} = {SPACING_PHONE.get(n, v)}.dp" for n, v in TOKENS["spacing"].items()] + ["}", ""]
    lines += ["object GOpacity {"] + [f"    const val {n} = {v}f" for n, v in TOKENS["opacity"].items()] + ["}", ""]
    lines += kotlin_grounds()
    return "\n".join(lines)


def kotlin_float(value: float) -> str:
    return f"{float(value):g}f" if "." in f"{float(value):g}" or "e" in f"{float(value):g}" else f"{value}f"


def kotlin_grounds() -> list[str]:
    lines = ["object GGlassValues {"]
    lines += [f"    const val {name} = {kotlin_float(value)}" for name, value in glass_constants()]
    lines += ["}", "", 
              "@Immutable", "data class GGlassKindValues(" + ", ".join(f"val {f}: Float" for f in KIND_FIELDS) + ")", "",
              "enum class GGlassKind(val values: GGlassKindValues) {"]
    lines += [f"    {name.upper()}(GGlassKindValues(" + ", ".join(f"{kotlin_float(k[f])}" for f in KIND_FIELDS) + ")),"
              for name, k in KINDS.items()]
    lines += ["}", "", 
              "object GGrounds {"]
    for name, a in AMBIANCES.items():
        l = a["light"]
        stops = ", ".join(kotlin_color(stop) for stop in a["stops"])
        ink = kotlin_color(a["ink"]) if "ink" in a else "null"
        shade = kotlin_color(a["shade"]) if "shade" in a else "null"
        lines.append(f"    val {name} = GGroundSpec(\"{name}\", GGroundMode.{a['mode'].upper()}, GGlassKind.{a['kind'].upper()}, "
                     f"{kotlin_float(a['angle'])}, listOf({stops}), GGroundLight({kotlin_color(l['color'])}, "
                     f"{kotlin_float(l['x'])}, {kotlin_float(l['y'])}, {kotlin_float(l['radius'])}, {kotlin_float(l['strength'])}), "
                     f"{kotlin_color(a['glass'])}, {ink}, {shade}"
                     + (f", accent = {kotlin_color(a['accent'])}" if "accent" in a else "") + ")")
    lines += ["    val all = listOf(" + ", ".join(AMBIANCES) + ")", "}", "",
               "object GGroundTones {"]
    for name, t in TONES.items():
        lines.append(f"    val {name} = GGroundTone({kotlin_float(t['veil'])}, {kotlin_color(t['ink'])}, {kotlin_float(t['ink2'])}, "
                     f"{kotlin_float(t['ink3'])}, {kotlin_float(t['liquid'])}, {kotlin_color(t['shade'])})")
    lines += ["}", "",
              "@Immutable",
              "data class GAccentTone(val accent: Color, val accentText: Color, val onAccent: Color, val selected: Float)", "",
              "object GAccentTones {"]
    for name, a in ACCENTS.items():
        lines.append(f"    val {name} = GAccentTone({kotlin_color(a['accent'])}, {kotlin_color(a['accentText'])}, "
                     f"{kotlin_color(a['onAccent'])}, {kotlin_float(a['selected'])})")
    lines += ["}", ""]
    return lines


def kotlin_motion() -> str:
    curves = {"easeInOut": "CubicBezierEasing(0.42f, 0f, 0.58f, 1f)", "easeOut": "CubicBezierEasing(0f, 0f, 0.58f, 1f)",
              "linear": "LinearEasing"}
    lines = [f"// {HEADER}", "package com.masmarino.gabarit", "",
             "import androidx.compose.animation.core.FiniteAnimationSpec",
             "import androidx.compose.animation.core.CubicBezierEasing",
             "import androidx.compose.animation.core.LinearEasing",
             "import androidx.compose.animation.core.spring",
             "import androidx.compose.animation.core.tween", "",
             "object GMotion {"]
    for name, a in ANIMATIONS.items():
        if a["curve"] == "spring":
            stiffness = (2 * math.pi / a["response"]) ** 2
            body = f"spring(dampingRatio = {kotlin_float(a['damping'])}, stiffness = {stiffness:.1f}f)"
        else:
            body = f"tween(durationMillis = {round(a['duration'] * 1000)}, easing = {curves[a['curve']]})"
        lines.append(f"    fun <T> {name}(): FiniteAnimationSpec<T> = {body}")
    lines += ["", 
              f"    const val pageRise = {kotlin_float(ANIMATIONS['page']['rise'])}",
              "", ]
    lines.append("    val millis: Map<String, Int> = mapOf(" + ", ".join(f"\"{name}\" to {round((a.get('duration') or a['response']) * 1000)}" for name, a in ANIMATIONS.items()) + ")")
    lines += ["}", ""]
    return "\n".join(lines)


def android_font(file: str) -> str:
    """IBMPlexSans-SemiBold.ttf → ibmplexsans_semibold (an Android font resource's name)."""
    return file.removesuffix(".ttf").lower().replace("-", "_")


def kotlin_text() -> str:
    lines = [f"// {HEADER}", "package com.masmarino.gabarit", "",
             "import androidx.compose.runtime.Immutable",
             "import androidx.compose.ui.text.TextStyle",
             "import androidx.compose.ui.text.font.Font",
             "import androidx.compose.ui.text.font.FontFamily",
             "import androidx.compose.ui.text.font.FontStyle",
             "import androidx.compose.ui.text.font.FontWeight",
             "import androidx.compose.ui.unit.sp", "",
              "object GFonts {"]
    for name, f in TOKENS["families"].items():
        fonts = []
        for weight, file in f["files"].items():
            if weight == "italic":
                fonts.append(f"Font(R.font.{android_font(file)}, FontWeight.Normal, FontStyle.Italic)")
            else:
                fonts.append(f"Font(R.font.{android_font(file)}, FontWeight.{WEIGHTS[weight]})")
        lines.append(f"    val {name} = FontFamily({', '.join(fonts)})")
    lines += ["}", "", "@Immutable", "data class GTypography("]
    for name, t in TOKENS["text"].items():
        size = t["phone"]
        lines.append(f"    val {name}: TextStyle = TextStyle(fontFamily = GFonts.{t['family']}, fontWeight = FontWeight.{WEIGHTS[t['weight']]}, "
                     f"fontSize = {size}.sp, lineHeight = {round(size * PLEX_LINE, 2)}.sp),")
    lines += [")", ""]
    return "\n".join(lines)


def kotlin_symbols() -> str:
    lines = [f"// {HEADER.replace('gabarit.json', 'symbols.json')}", "package com.masmarino.gabarit", "",
             "object GSymbols {", "    val characters: Map<String, Char> = mapOf("]
    lines += [f'        "{sf}" to \'\\u{GLYPHS[ph]}\',' for sf, ph in SYMBOLS.items()]
    lines += ["    )", "",
              "    fun glyph(symbol: String): Pair<Char, Boolean>? {",
              "        val parts = symbol.split(\".\")",
              "        val plain = parts.filter { it != \"fill\" }.joinToString(\".\")",
              "        return characters[plain]?.let { it to (plain.length < symbol.length) }",
              "    }", "}", ""]
    return "\n".join(lines)
