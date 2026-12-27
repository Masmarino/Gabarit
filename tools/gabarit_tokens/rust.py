import re

from .source import AMBIANCES, ANIMATIONS, HEADER, KINDS, KIND_FIELDS, PALETTE, PLEX_LINE, TOKENS, camel, resolve
from .tone import ACCENTS, ROLES, TONES, glass_constants


def snake(name: str) -> str:
    """textPrimary → text_primary, slate900 → slate_900."""
    out = re.sub(r"(?<=[a-z])([A-Z])", r"_\1", name)
    out = re.sub(r"(?<=[a-z])([0-9])", r"_\1", out)
    return out.lower()


def rust_float(value: float) -> str:
    text = f"{float(value):g}"
    return text if "." in text or "e" in text else text + ".0"


def rust_rgba(value: str) -> str:
    code, opacity, name = resolve(value)
    if name:
        base = f"palette::{snake(name).upper()}"
        return base if opacity == 1 else f"{base}.opacity({rust_float(opacity)})"
    return f"GRgba::hex(0x{code})" if opacity == 1 else f"GRgba::hexa(0x{code}, {rust_float(opacity)})"


def rust() -> str:
    lines = [f"// {HEADER}", "",
              "",
             "#![cfg_attr(rustfmt, rustfmt::skip)]", "",
             "#[derive(Clone, Copy, Debug, PartialEq)]",
             "pub struct GRgba {",
             "    pub red: f32,", "    pub green: f32,", "    pub blue: f32,", "    pub alpha: f32,",
             "}", "",
             "impl GRgba {",
             "    pub const fn hex(hex: u32) -> Self {",
             "        Self::hexa(hex, 1.0)",
             "    }", "",
             "    pub const fn hexa(hex: u32, alpha: f32) -> Self {",
             "        Self {",
             "            red: ((hex >> 16) & 0xFF) as f32 / 255.0,",
             "            green: ((hex >> 8) & 0xFF) as f32 / 255.0,",
             "            blue: (hex & 0xFF) as f32 / 255.0,",
             "            alpha,",
             "        }",
             "    }", "",
             "    pub const fn opacity(self, alpha: f32) -> Self {",
             "        Self { alpha, ..self }",
             "    }",
             "}", "",
             "pub mod palette {",
             "    use super::GRgba;", ""]
    lines += [f"    pub const {snake(name).upper()}: GRgba = GRgba::hex(0x{code[1:]});" for name, code in PALETTE.items()]
    lines += ["}", "",
              "#[derive(Clone, Copy, Debug, PartialEq)]",
              "pub struct GColorRoles<C> {"]
    lines += [f"    pub {snake(name)}: C," for name in ROLES]
    lines += ["}", "",
              "impl<C: Copy> GColorRoles<C> {",
              "    pub fn map<D>(&self, f: impl Fn(C) -> D) -> GColorRoles<D> {",
              "        GColorRoles {"]
    lines += [f"            {snake(name)}: f(self.{snake(name)})," for name in ROLES]
    lines += ["        }", "    }", "}", "", "pub type GColorValues = GColorRoles<GRgba>;", ""]
    for theme, key in (("LIGHT", "light"), ("DARK", "dark")):
        lines.append(f"pub const {theme}: GColorValues = GColorRoles {{")
        lines += [f"    {snake(name)}: {rust_rgba(v[key])}," for name, v in ROLES.items()]
        lines += ["};", ""]
    for kind in ("radius", "spacing", "opacity"):
        lines += [f"pub mod {kind} {{"] + [f"    pub const {snake(n).upper()}: f32 = {rust_float(v)};"
                                           for n, v in TOKENS[kind].items()] + ["}", ""]
    lines += rust_grounds()
    lines += ["#[derive(Clone, Copy, Debug, PartialEq)]",
              "pub struct GShadowSpec {",
              "    pub color: GRgba,", "    pub radius: f32,", "    pub x: f32,", "    pub y: f32,",
              "}", "", "pub mod shadows {", "    use super::*;", ""]
    for name, s in TOKENS["shadows"].items():
        lines.append(f"    pub const {snake(name).upper()}: GShadowSpec = GShadowSpec {{ color: {rust_rgba(s['color'])}, "
                     f"radius: {rust_float(s['radius'])}, x: {rust_float(s['x'])}, y: {rust_float(s['y'])} }};")
    lines += ["}", "",
              "#[derive(Clone, Copy, Debug, PartialEq)]",
              "pub enum GAnimationCurve {",
              "    Spring { response: f32, damping: f32 },",
              "    EaseInOut { duration: f32 },",
              "    EaseOut { duration: f32 },",
              "    Linear { duration: f32 },",
              "}", "", "pub mod animations {", "    use super::GAnimationCurve;", ""]
    for name, a in ANIMATIONS.items():
        curve = (f"Spring {{ response: {rust_float(a['response'])}, damping: {rust_float(a['damping'])} }}"
                 if a["curve"] == "spring" else f"{camel(a['curve'])} {{ duration: {rust_float(a['duration'])} }}")
        lines.append(f"    pub const {snake(name).upper()}: GAnimationCurve = GAnimationCurve::{curve};")
    lines += [f"    pub const PAGE_RISE: f32 = {rust_float(ANIMATIONS['page']['rise'])};"]
    lines += ["}", "",
              "#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]",
              "pub enum GFamily {"]
    lines += [f"    {camel(name)}," for name in TOKENS["families"]]
    lines += ["}", "", "impl GFamily {", "    pub const fn name(self) -> &'static str {", "        match self {"]
    lines += [f"            GFamily::{camel(name)} => \"{f['name']}\"," for name, f in TOKENS["families"].items()]
    lines += ["        }", "    }", "}", "",
              "pub const FONT_FILES: &[(&str, &[u8])] = &["]
    lines += [f"    (\"{file}\", include_bytes!(\"../../fonts/{file}\")),"
              for f in TOKENS["families"].values() for file in f["files"].values()]
    lines += ["];", "",
              "#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]",
              "pub enum GWeight {", "    Regular,", "    Medium,", "    Semibold,", "}", "",
              "#[derive(Clone, Copy, Debug, PartialEq)]",
              "pub struct GTextStyle {",
              "    pub family: GFamily,", "    pub weight: GWeight,", "    pub phone: f32,", "    pub desktop: f32,",
              "    pub system: &'static str,",
              "}", "",
              f"pub const LINE_HEIGHT: f32 = {rust_float(PLEX_LINE)};", "",
              "pub mod text {", "    use super::*;", ""]
    for name, t in TOKENS["text"].items():
        lines.append(f"    pub const {snake(name).upper()}: GTextStyle = GTextStyle {{ family: GFamily::{camel(t['family'])}, "
                     f"weight: GWeight::{camel(t['weight'])}, phone: {rust_float(t['phone'])}, "
                     f"desktop: {rust_float(t['desktop'])}, system: \"{t['system']}\" }};")
    lines += ["}", ""]
    return "\n".join(lines)


def rust_grounds() -> list[str]:
    lines = ["pub mod glass {"]
    lines += [f"    pub const {snake(name).upper()}: f32 = {rust_float(value)};" for name, value in glass_constants()]
    lines += ["}", "",
              "#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]",
              "pub enum GGroundMode {", "    Light,", "    Dark,", "}", "",
              "#[derive(Clone, Copy, Debug, PartialEq)]",
              "pub struct GGlassKindValues {"]
    lines += [f"    pub {snake(f)}: f32," for f in KIND_FIELDS]
    lines += ["}", "", "#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]", "pub enum GGlassKind {"]
    lines += [f"    {camel(name)}," for name in KINDS]
    lines += ["}", "", "impl GGlassKind {", "    pub const fn values(self) -> GGlassKindValues {", "        match self {"]
    for name, k in KINDS.items():
        lines.append(f"            GGlassKind::{camel(name)} => GGlassKindValues {{ "
                     + ", ".join(f"{snake(f)}: {rust_float(k[f])}" for f in KIND_FIELDS) + " },")
    lines += ["        }", "    }", "}", "",
              "#[derive(Clone, Copy, Debug, PartialEq)]",
              "pub struct GGroundLight {", "    pub color: GRgba,", "    pub x: f32,", "    pub y: f32,",
              "    pub radius: f32,", "    pub strength: f32,", "}", "",
              "#[derive(Clone, Copy, Debug, PartialEq)]",
              "pub struct GGroundSpec {", "    pub name: &'static str,", "    pub mode: GGroundMode,",
              "    pub kind: GGlassKind,", "    pub angle: f32,", "    pub stops: &'static [GRgba],",
              "    pub light: GGroundLight,", "    pub glass: GRgba,", "    pub ink: Option<GRgba>,",
              "    pub shade: Option<GRgba>,", "}", "",
              "pub mod grounds {", "    use super::*;", ""]
    for name, a in AMBIANCES.items():
        l = a["light"]
        opt = lambda key: f"Some({rust_rgba(a[key])})" if key in a else "None"
        stops = ", ".join(rust_rgba(stop) for stop in a["stops"])
        lines.append(f"    pub const {snake(name).upper()}: GGroundSpec = GGroundSpec {{ name: \"{name}\", "
                     f"mode: GGroundMode::{camel(a['mode'])}, kind: GGlassKind::{camel(a['kind'])}, "
                     f"angle: {rust_float(a['angle'])}, stops: &[{stops}], light: GGroundLight {{ "
                     f"color: {rust_rgba(l['color'])}, x: {rust_float(l['x'])}, y: {rust_float(l['y'])}, "
                     f"radius: {rust_float(l['radius'])}, strength: {rust_float(l['strength'])} }}, "
                     f"glass: {rust_rgba(a['glass'])}, ink: {opt('ink')}, shade: {opt('shade')} }};")
    lines += ["", "    pub const ALL: &[GGroundSpec] = &[" + ", ".join(snake(n).upper() for n in AMBIANCES) + "];", "",
              ]
    for name, a in AMBIANCES.items():
        if "accent" in a:
            lines.append(f"    pub const {snake(name).upper()}_ACCENT: GRgba = {rust_rgba(a['accent'])};")
    lines += ["", 
              "    pub fn accent(name: &str) -> Option<GRgba> {", "        match name {"]
    for name, a in AMBIANCES.items():
        if "accent" in a:
            lines.append(f"            \"{name}\" => Some({snake(name).upper()}_ACCENT),")
    lines += ["            _ => None,", "        }", "    }",
              "}", "",
              "#[derive(Clone, Copy, Debug, PartialEq)]",
              "pub struct GGroundToneValues {", "    pub veil: f32,", "    pub ink: GRgba,", "    pub ink2: f32,",
              "    pub ink3: f32,", "    pub liquid: f32,", "    pub shade: GRgba,", "}", "",
              "pub mod tones {", "    use super::*;", ""]
    for name, t in TONES.items():
        lines.append(f"    pub const {snake(name).upper()}: GGroundToneValues = GGroundToneValues {{ veil: {rust_float(t['veil'])}, "
                     f"ink: {rust_rgba(t['ink'])}, ink2: {rust_float(t['ink2'])}, ink3: {rust_float(t['ink3'])}, "
                     f"liquid: {rust_float(t['liquid'])}, shade: {rust_rgba(t['shade'])} }};")
    lines += ["}", "",
              "#[derive(Clone, Copy, Debug, PartialEq)]",
              "pub struct GAccentTone {", "    pub accent: GRgba,", "    pub accent_text: GRgba,", "    pub on_accent: GRgba,",
              "    pub selected: f32,", "}", "",
               "pub mod accent_tones {", "    use super::*;", ""]
    for name, a in ACCENTS.items():
        lines.append(f"    pub const {snake(name).upper()}: GAccentTone = GAccentTone {{ accent: {rust_rgba(a['accent'])}, "
                     f"accent_text: {rust_rgba(a['accentText'])}, on_accent: {rust_rgba(a['onAccent'])}, "
                     f"selected: {rust_float(a['selected'])} }};")
    lines += ["}", ""]
    return lines
