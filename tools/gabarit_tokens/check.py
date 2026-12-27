from .source import AMBIANCES, KINDS
from .tone import ACCENTS, EDGE_MINIMUM, TEXT_MINIMUM, TONES, ambiance_points, contrast, laid, rgb


def check_grounds() -> list[str]:
    problems = []
    for name, ambiance in AMBIANCES.items():
        t = TONES[name]
        if t["veil"] is None:
            problems.append(f"{name}: no veil lets its ink reach {TEXT_MINIMUM}:1")
            continue
        if t["veil"] > 0.5:
            problems.append(f"{name}: needs a veil of {t['veil']} (more than 0.5): its ground is too close to its ink")
        kind = KINDS[ambiance["kind"]]
        ink, glass = rgb(t["ink"]), rgb(ambiance["glass"])
        surfaces = {"ground": [], "thin": [kind["thin"]], "regular": [kind["regular"]], "thick": [kind["thick"]]}
        for point in ambiance_points(ambiance):
            veiled = laid(glass, t["veil"], point)
            for surface, layers in surfaces.items():
                under = veiled
                for opacity in layers:
                    under = laid(glass, opacity, under)
                for step, alpha, minimum in (("ink", 1, TEXT_MINIMUM), ("ink2", t["ink2"], TEXT_MINIMUM),
                                             ("ink3", t["ink3"], EDGE_MINIMUM)):
                    value = contrast(laid(ink, alpha, under), under)
                    if value < minimum - 1e-9:
                        problems.append(f"{name}: {step} on {surface}, {value:.2f}:1 < {minimum}:1")
            under = laid((1, 1, 1), t["liquid"], veiled)
            if contrast(ink, under) < TEXT_MINIMUM - 1e-9:
                problems.append(f"{name}: ink on the liquid glass, {contrast(ink, under):.2f}:1")
        if name in ACCENTS:
            a = ACCENTS[name]
            if a["edge"] < EDGE_MINIMUM - 1e-9:
                problems.append(f"{name}: its accent against the ground, {a['edge']:.2f}:1 < {EDGE_MINIMUM}:1")
            if a["onAccentContrast"] < TEXT_MINIMUM - 1e-9:
                problems.append(f"{name}: the ink on its accent, {a['onAccentContrast']:.2f}:1 < {TEXT_MINIMUM}:1")
        if not 2 <= len(ambiance["stops"]) <= 4:
            problems.append(f"{name}: {len(ambiance['stops'])} stops (2 to 4)")
    return problems
