from __future__ import annotations

import math

from .source import AMBIANCES, APPS, GLASS, KINDS, TOKENS, camel, resolve

TEXT_MINIMUM = 4.5
EDGE_MINIMUM = 3.0


def rgb(code: str) -> tuple[float, float, float]:
    code = code.lstrip("#")
    return tuple(int(code[index:index + 2], 16) / 255 for index in (0, 2, 4))


def luminance(colour: tuple[float, float, float]) -> float:
    def channel(c: float) -> float:
        return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4
    r, g, b = (channel(c) for c in colour)
    return 0.2126 * r + 0.7152 * g + 0.0722 * b


def contrast(a, b) -> float:
    la, lb = luminance(a), luminance(b)
    return (max(la, lb) + 0.05) / (min(la, lb) + 0.05)


def laid(top, opacity: float, under):
    return tuple(t * opacity + u * (1 - opacity) for t, u in zip(top, under))


def ambiance_ink(ambiance: dict) -> str:
    return ambiance.get("ink") or "#" + resolve(APPS["textPrimary"][ambiance["mode"]])[0]


def ambiance_shade(ambiance: dict) -> str:
    if "shade" in ambiance:
        return ambiance["shade"]
    darkest = min(ambiance["stops"], key=lambda stop: luminance(rgb(stop)))
    return "#" + "".join(f"{round(round(c * 255) * 0.3):02X}" for c in rgb(darkest))


def light_stop(ambiance: dict) -> int:
    angle = math.radians(ambiance["angle"])
    dx, dy = math.sin(angle), -math.cos(angle)
    light = ambiance["light"]
    reach = (abs(dx) + abs(dy)) / 2
    along = ((light["x"] - 0.5) * dx + (light["y"] - 0.5) * dy) / reach / 2 + 0.5
    along = min(max(along, 0.0), 1.0)
    return round(along * (len(ambiance["stops"]) - 1))


def ambiance_points(ambiance: dict) -> list:
    stops = [rgb(stop) for stop in ambiance["stops"]]
    light = ambiance["light"]
    return stops + [laid(rgb(light["color"]), light["strength"], stops[light_stop(ambiance)])]


def card_fill(ambiance: dict) -> tuple[str, float]:
    """A card is a veil the ground shows through: white on a light ground, ink on a dark one."""
    shares, tinted = GLASS["card"], "Tinted" if ambiance["kind"] == "tinted" else ""
    if ambiance["mode"] == "light":
        return "#FFFFFF", shares[f"light{tinted}"]
    black = all(rgb(stop) == (0, 0, 0) for stop in ambiance["stops"])
    return ambiance_ink(ambiance), shares["black" if black else f"dark{tinted}"]


def tone(ambiance: dict) -> dict:
    kind = KINDS[ambiance["kind"]]
    ink, glass, points = rgb(ambiance_ink(ambiance)), rgb(ambiance["glass"]), ambiance_points(ambiance)
    inks = GLASS["ink"]

    card, share = card_fill(ambiance)

    def holds(veil: float, alpha: float, minimum: float, white: float = 0, on_card: bool = False) -> bool:
        for point in points:
            under = laid((1, 1, 1), white, laid(glass, veil, point))
            if on_card:
                under = laid(rgb(card), share, under)
            if contrast(laid(ink, alpha, under), under) < minimum:
                return False
        return True

    steps = [step / 100 for step in range(101)]
    veil = next((v for v in steps if holds(v, 1, TEXT_MINIMUM) and holds(v, inks["secondaryMax"], TEXT_MINIMUM)
                 and holds(v, inks["discretMax"], EDGE_MINIMUM)), None)
    if veil is None:
        return {"veil": None}
    ink2 = next(a for a in steps if a >= inks["secondary"] - 1e-9 and holds(veil, a, TEXT_MINIMUM)
                and holds(veil, a, TEXT_MINIMUM, on_card=True))
    ink3 = next(a for a in steps if a >= inks["discret"] - 1e-9 and holds(veil, a, EDGE_MINIMUM)
                and holds(veil, a, EDGE_MINIMUM, on_card=True))
    liquid = next((w for w in reversed(steps) if w <= kind["liquid"] + 1e-9 and holds(veil, 1, TEXT_MINIMUM, w)), 0.0)
    return {"veil": veil, "ink": ambiance_ink(ambiance), "ink2": ink2, "ink3": ink3, "liquid": liquid,
            "shade": ambiance_shade(ambiance)}


TONES = {name: tone(ambiance) for name, ambiance in AMBIANCES.items()}
ACCENT = TOKENS["ground"]["accent"]


def mixed(a, b, amount: float):
    return tuple(x + (y - x) * amount for x, y in zip(a, b))


def to_hex(colour) -> str:
    return "#" + "".join(f"{round(c * 255):02X}" for c in colour)


def accent_surfaces(ambiance: dict, t: dict) -> list:
    kind, glass = KINDS[ambiance["kind"]], rgb(ambiance["glass"])
    out = []
    for point in ambiance_points(ambiance):
        veiled = laid(glass, t["veil"], point)
        out.append(veiled)
        out += [laid(glass, kind[name], veiled) for name in ("thin", "regular", "thick")]
        card, share = card_fill(ambiance)
        out.append(laid(rgb(card), share, veiled))
    return out


def accent_tone(ambiance: dict, t: dict) -> dict | None:
    if "accent" not in ambiance or t["veil"] is None:
        return None
    accent, ink = rgb(ambiance["accent"]), rgb(t["ink"])
    surfaces = accent_surfaces(ambiance, t)
    step = ACCENT["step"]
    amounts = [min(index * step, 1.0) for index in range(int(round(1 / step)) + 1)]
    text = next(mixed(accent, ink, amount) for amount in amounts
                if all(contrast(mixed(accent, ink, amount), under) >= TEXT_MINIMUM - 1e-9 for under in surfaces))
    glass = rgb(ambiance["glass"])
    fills = [accent] + [laid(accent, GLASS["control"]["prominent"], laid(glass, t["veil"], point))
                        for point in ambiance_points(ambiance)]
    inks = [rgb("#" + resolve(value)[0]) for value in ACCENT["inks"]]
    on = max(inks, key=lambda candidate: min(contrast(candidate, fill) for fill in fills))
    return {"accent": ambiance["accent"].upper(), "accentText": to_hex(text), "onAccent": to_hex(on),
            "selected": ACCENT["selected"][ambiance["mode"]],
            "onAccentContrast": min(contrast(on, fill) for fill in fills),
            "edge": min(contrast(accent, laid(glass, t["veil"], point)) for point in ambiance_points(ambiance))}


ACCENTS = {name: accent for name, ambiance in AMBIANCES.items()
           if (accent := accent_tone(ambiance, TONES[name]))}


def hexa_opacity(code: str, opacity: float) -> str:
    return f"{code}/{round(opacity, 4):g}"


def glass_roles(name: str) -> dict:
    ambiance, t, kind = AMBIANCES[name], TONES[name], KINDS[AMBIANCES[name]["kind"]]
    return {
        "ink": t["ink"], "ink2": hexa_opacity(t["ink"], t["ink2"]), "ink3": hexa_opacity(t["ink"], t["ink3"]),
        "groundVeil": hexa_opacity(ambiance["glass"], t["veil"]),
        "glassThin": hexa_opacity(ambiance["glass"], kind["thin"]),
        "glassRegular": hexa_opacity(ambiance["glass"], kind["regular"]),
        "glassThick": hexa_opacity(ambiance["glass"], kind["thick"]),
        "glassLiquid": hexa_opacity("#FFFFFF", t["liquid"]),
        "glassRim": hexa_opacity("#FFFFFF", kind["rim"]), "glassRimEdge": hexa_opacity("#FFFFFF", kind["rimEdge"]),
        "liquidRim": hexa_opacity("#FFFFFF", kind["liquidRim"]),
        "liquidRimSoft": hexa_opacity("#FFFFFF", kind["liquidRimSoft"]),
        "glassRimTop": hexa_opacity("#FFFFFF", kind["rimTop"]),
        "glassRimBottom": hexa_opacity("#FFFFFF", kind["rimBottom"]),
        "glassSheen": hexa_opacity("#FFFFFF", kind["sheen"]),
        "liquidRimTop": hexa_opacity("#FFFFFF", kind["liquidRimTop"]),
        "liquidRimBottom": hexa_opacity("#FFFFFF", kind["liquidRimBottom"]),
        "liquidSheen": hexa_opacity("#FFFFFF", kind["liquidSheen"]),
        "glassShadow": hexa_opacity(t["shade"], kind["shadow"]),
        "glassShadowNear": hexa_opacity(t["shade"], kind["shadowNear"]),
        "liquidShadow": hexa_opacity(t["shade"], kind["liquidShadow"]),
        "glassHollow": hexa_opacity(t["shade"], kind["hollow"]),
    }


def apps_roles() -> dict:
    if any(TONES[name]["veil"] is None for name in ("light", "dark")):
        return APPS
    light, dark = glass_roles("light"), glass_roles("dark")
    return APPS | {role: {"light": light[role], "dark": dark[role]} for role in light}


ROLES = apps_roles()


def glass_constants() -> list[tuple[str, float]]:
    out = [("blurContent", GLASS["blur"]["content"]), ("blurLiquid", GLASS["blur"]["liquid"]),
           ("saturationContent", GLASS["saturation"]["content"]), ("saturationLiquid", GLASS["saturation"]["liquid"]),
           ("brightnessLiquid", GLASS["brightness"]["liquid"]), ("reduced", GLASS["reduced"])]
    out += [(f"flat{camel(name)}", value) for name, value in GLASS["flat"].items()]
    out += [(f"card{camel(name)}", value) for name, value in GLASS["card"].items()]
    out += [(f"shadow{camel(name)}", value) for name, value in GLASS["shadow"].items() if name.startswith("liquid")]
    out += [(f"ink{camel(name)}", value) for name, value in GLASS["ink"].items()]
    out += [(f"control{camel(name)}", value) for name, value in GLASS["control"].items()]
    out += [("textMinimum", TEXT_MINIMUM), ("edgeMinimum", EDGE_MINIMUM)]
    return out
