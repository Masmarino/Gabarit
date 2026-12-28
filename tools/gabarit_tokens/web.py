import re

from .source import AMBIANCES, GLASS, HEADER, KINDS, PALETTE, TOKENS, css_name, resolve
from .tone import ACCENT, ACCENTS, EDGE_MINIMUM, ROLES, TEXT_MINIMUM, TONES, ambiance_ink, card_fill, glass_roles, hexa_opacity, laid, rgb

# The web draws the glass flat, as GPUI does: a share of ink and a line, no rim, no sheen, no shadow.
APPS_ONLY = ("glassRim", "glassRimEdge", "liquidRim", "liquidRimSoft", "glassRimTop", "glassRimBottom", "glassSheen",
             "liquidRimTop", "liquidRimBottom", "liquidSheen", "glassShadow", "glassShadowNear", "liquidShadow",
             "glassThin", "glassRegular", "glassThick", "glassLiquid", "glassHollow")


def web_palette() -> str:
    lines = [f"// {HEADER}",
             ":root {"]
    for index, group in enumerate(TOKENS["palette"]):
        if index:
            lines.append("")
        lines += [f"  --{css_name(name)}: {code.lower()};" for name, code in group["colors"].items()]
    return "\n".join(lines + ["}", ""])


def css_rgba(value: str) -> str:
    code, opacity, _ = resolve(value)
    if opacity == 1:
        return f"#{code.lower()}"
    channels = ", ".join(str(int(code[index:index + 2], 16)) for index in (0, 2, 4))
    return f"rgba({channels}, {opacity:g})"


def web_geometry(text: str) -> str:
    floating = TOKENS["shadows"]["floating"]
    shadow = (f"{floating['x']:g}px {floating['y']:g}px {floating['radius']:g}px "
              f"{css_rgba(floating['color'])}")
    return text.replace("{floating}", shadow)



def web_depth(key: str) -> list[str]:
    depth = TOKENS["semantic"]["web"]["depth"]
    lines = ["", ]
    lines += [f"  --{name}: {css_rgba(ROLES[role][key])};" for name, role in depth["roles"].items()]
    lines += [f"  --{name}: {web_geometry(recipe)};" for name, recipe in depth["recipes"].items()]
    return lines


def css_ground(ambiance: dict) -> str:
    light = ambiance["light"]
    stops = ", ".join(ambiance["stops"]).lower()
    return (f"\n    radial-gradient(circle {light['radius'] * 100:g}vmax at {light['x'] * 100:g}% {light['y'] * 100:g}%, "
            f"{css_rgba(hexa_opacity(light['color'], light['strength']))} 0%, transparent 100%),"
            f"\n    linear-gradient({ambiance['angle']:g}deg, {stops})")


GLASS_SHARES = {"glass-thin": 0.04, "glass-hollow": 0.05, "glass-nested": 0.05, "glass-liquid-thin": 0.06,
                "glass-regular": 0, "glass-liquid-nested": 0.08}
OPAQUE_SHARE, TINTED_SHARE, SELECTED_SHARE = 0.07, 0.02, 0.10


def glass_base(name: str) -> tuple:
    """What an opaque glass is made of: the glass colour, or on a tinted ground what is seen through its veil."""
    ambiance = AMBIANCES[name]
    glass = rgb(ambiance["glass"])
    if ambiance["kind"] != "tinted":
        return glass
    stops = [rgb(stop) for stop in ambiance["stops"]]
    mean = tuple(sum(channel) / len(stops) for channel in zip(*stops))
    return laid(glass, TONES[name]["veil"], mean)


def web_materials(name: str) -> dict:
    """The glasses of GPUI's `GMaterial::tint`: a share of ink over the ground, or over the opaque glass."""
    ink = ambiance_ink(AMBIANCES[name])

    def opaque(share: float) -> str:
        return "#" + "".join(f"{round(c * 255):02x}" for c in laid(rgb(ink), share, glass_base(name)))

    if AMBIANCES[name]["kind"] == "tinted":
        materials = {glass: opaque(TINTED_SHARE) for glass in (*GLASS_SHARES, "glass-thick", "glass-liquid")}
    else:
        materials = {glass: css_rgba(hexa_opacity(ink, share)) for glass, share in GLASS_SHARES.items()}
        materials |= {glass: opaque(OPAQUE_SHARE) for glass in ("glass-thick", "glass-liquid")}
    materials["glass-regular"] = css_rgba(hexa_opacity(*card_fill(AMBIANCES[name])))
    return materials | {"glass-selected": css_rgba(hexa_opacity(ink, SELECTED_SHARE))}


def web_ambiance(name: str) -> list[str]:
    roles = glass_roles(name)
    lines = [f"  --gbt-ground:{css_ground(AMBIANCES[name])};"]
    lines += [f"  --gbt-{css_role(role)}: {css_rgba(value)};" for role, value in roles.items() if role not in APPS_ONLY]
    lines += [f"  --gbt-{glass}: {value};" for glass, value in web_materials(name).items()]
    if name in ACCENTS:
        a = ACCENTS[name]
        lines += [f"  --gbt-ground-accent: {css_rgba(a['accent'])};",
                  f"  --gbt-ground-accent-text: {css_rgba(a['accentText'])};",
                  f"  --gbt-ground-on-accent: {css_rgba(a['onAccent'])};",
                  f"  --gbt-ground-selected-fill: {css_rgba(hexa_opacity(a['accent'], a['selected']))};"]
    return lines


def web_ground_ts() -> str:
    def number(value: float) -> str:
        return f"{value:g}"

    lines = [f"// {HEADER}", "", "import type { GroundAmbiance, GroundKind } from './ground-types'", "",
             "export const GROUND_AMBIANCES = {"]
    for name, ambiance in AMBIANCES.items():
        light = ambiance["light"]
        stops = ", ".join(f"'{stop.upper()}'" for stop in ambiance["stops"])
        lines += [f"  {name}: {{", f"    mode: '{ambiance['mode']}',", f"    kind: '{ambiance['kind']}',",
                  f"    angle: {number(ambiance['angle'])},", f"    stops: [{stops}],",
                  f"    light: {{ color: '{light['color'].upper()}', x: {number(light['x'])}, y: {number(light['y'])}, "
                  f"strength: {number(light['strength'])} }},",
                  f"    glass: '{ambiance['glass'].upper()}',", f"    ink: '{ambiance_ink(ambiance).upper()}',"]
        card, opacity = card_fill(ambiance)
        lines.append(f"    card: {{ color: '{card.upper()}', opacity: {number(opacity)} }},")
        if "accent" in ambiance:
            lines.append(f"    accent: '{ambiance['accent'].upper()}',")
        lines.append("  },")
    lines += ["} as const satisfies Record<string, GroundAmbiance>", "",
              "export const GROUND_KINDS: Record<GroundKind, { thin: number; regular: number; thick: number }> = {"]
    for name, kind in KINDS.items():
        lines.append(f"  {name}: {{ thin: {number(kind['thin'])}, regular: {number(kind['regular'])}, "
                     f"thick: {number(kind['thick'])} }},")
    inks = ", ".join(f"'#{resolve(value)[0]}'" for value in ACCENT["inks"])
    lines += ["}", "", 
              "export const GROUND_RULE = {", f"  text: {number(TEXT_MINIMUM)},", f"  edge: {number(EDGE_MINIMUM)},",
              f"  secondaryMax: {number(GLASS['ink']['secondaryMax'])},",
              f"  discretMax: {number(GLASS['ink']['discretMax'])},",
              f"  prominent: {number(GLASS['control']['prominent'])},", f"  step: {number(ACCENT['step'])},",
              f"  selected: {{ light: {number(ACCENT['selected']['light'])}, "
              f"dark: {number(ACCENT['selected']['dark'])} }},",
              f"  inks: [{inks}],", "} as const", ""]
    return "\n".join(lines)


def css_role(role: str) -> str:
    """glassRimEdge → glass-rim-edge, ink2 → ink-2."""
    return re.sub(r"([A-Z0-9])", lambda m: "-" + m.group(1).lower(), role)


def web_glass(key: str) -> list[str]:
    lines = ["", ]
    lines += web_ambiance(key)
    lines += [f"  --gbt-radius-glass: {TOKENS['radius']['glass']}px;", f"  --gbt-radius-row: {TOKENS['radius']['row']}px;",
              f"  --gbt-space-page: {TOKENS['spacing']['page']}px;", f"  --gbt-space-gap: {TOKENS['spacing']['gap']}px;"]
    return lines


def web_grounds() -> str:
    lines = [f"// {HEADER}"]
    for name in AMBIANCES:
        lines += ["", f"@mixin ambiance-{css_role(name)} {{"] + web_ambiance(name)
        lines += [f"  color-scheme: {AMBIANCES[name]['mode']};", "}"]
    return "\n".join(lines) + "\n"


def web_themes() -> str:
    def block(items: list[dict]) -> list[str]:
        out = []
        for item in items:
            if item.get("blank"):
                out.append("")
            else:
                value = item["value"]
                value = f"var(--{css_name(value)})" if value in PALETTE else value
                out.append(f"  --{item['name']}: {web_geometry(value)};")
        return out

    web = TOKENS["semantic"]["web"]
    lines = [f"// {HEADER}", "", "@mixin light-tokens {"] + block(web["light"]) + web_depth("light")
    lines += web_glass("light")
    lines += ["}", "", "@mixin dark-tokens {"] + block(web["dark"]) + web_depth("dark") + web_glass("dark") + ["}"]
    radii = {name: step for name, step in web["radius"].items()}
    lines += ["", "@mixin shape-tokens {"]
    lines += [f"  --{name}: {TOKENS['radius'][step]}px;" for name, step in radii.items()] + ["}"]
    return "\n".join(lines) + "\n"
