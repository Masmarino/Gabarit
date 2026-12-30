use crate::tokens::{
    self, GAccentTone, GGlassKind, GGroundMode, GGroundSpec, GGroundToneValues, GRgba, glass,
};

type Rgb = [f64; 3];

pub(crate) fn rgb(color: GRgba) -> Rgb {
    [color.red as f64, color.green as f64, color.blue as f64]
}

pub fn luminance(c: Rgb) -> f64 {
    fn channel(v: f64) -> f64 {
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    }
    0.2126 * channel(c[0]) + 0.7152 * channel(c[1]) + 0.0722 * channel(c[2])
}

pub fn contrast(a: Rgb, b: Rgb) -> f64 {
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

pub fn laid(top: Rgb, opacity: f64, under: Rgb) -> Rgb {
    [0, 1, 2].map(|i| top[i] * opacity + under[i] * (1.0 - opacity))
}

fn round_half_even(value: f64) -> f64 {
    let floor = value.floor();
    let diff = value - floor;
    if (diff - 0.5).abs() < 1e-12 {
        if floor % 2.0 == 0.0 {
            floor
        } else {
            floor + 1.0
        }
    } else {
        value.round()
    }
}

pub fn ink(spec: &GGroundSpec) -> GRgba {
    spec.ink.unwrap_or(match spec.mode {
        GGroundMode::Light => tokens::LIGHT.text_primary,
        GGroundMode::Dark => tokens::DARK.text_primary,
    })
}

pub fn shade(spec: &GGroundSpec) -> GRgba {
    if let Some(shade) = spec.shade {
        return shade;
    }
    let darkest = spec
        .stops
        .iter()
        .copied()
        .min_by(|a, b| luminance(rgb(*a)).total_cmp(&luminance(rgb(*b))))
        .expect("a ground has a stop");
    let byte = |v: f32| (round_half_even((v as f64 * 255.0).round() * 0.3) / 255.0) as f32;
    GRgba {
        red: byte(darkest.red),
        green: byte(darkest.green),
        blue: byte(darkest.blue),
        alpha: 1.0,
    }
}

pub fn light_stop(spec: &GGroundSpec) -> usize {
    let angle = (spec.angle as f64).to_radians();
    let (dx, dy) = (angle.sin(), -angle.cos());
    let reach = (dx.abs() + dy.abs()) / 2.0;
    let (x, y) = (spec.light.x as f64, spec.light.y as f64);
    let along = (((x - 0.5) * dx + (y - 0.5) * dy) / reach / 2.0 + 0.5).clamp(0.0, 1.0);
    round_half_even(along * (spec.stops.len() - 1) as f64) as usize
}

pub fn worst_points(spec: &GGroundSpec) -> Vec<Rgb> {
    let mut points: Vec<Rgb> = spec.stops.iter().map(|s| rgb(*s)).collect();
    let under = rgb(spec.stops[light_stop(spec)]);
    points.push(laid(
        rgb(spec.light.color),
        spec.light.strength as f64,
        under,
    ));
    points
}

/// A card is a veil the ground shows through: white on a light ground, ink on a dark one.
pub fn card_fill(spec: &GGroundSpec) -> GRgba {
    let tinted = spec.kind == GGlassKind::Tinted;
    let black = spec.stops.iter().all(|stop| rgb(*stop) == [0.0; 3]);
    let (color, alpha) = match spec.mode {
        GGroundMode::Light if tinted => (GRgba::hex(0xFFFFFF), glass::CARD_LIGHT_TINTED),
        GGroundMode::Light => (GRgba::hex(0xFFFFFF), glass::CARD_LIGHT),
        GGroundMode::Dark if black => (ink(spec), glass::CARD_BLACK),
        GGroundMode::Dark if tinted => (ink(spec), glass::CARD_DARK_TINTED),
        GGroundMode::Dark => (ink(spec), glass::CARD_DARK),
    };
    GRgba { alpha, ..color }
}

pub fn tone(spec: &GGroundSpec) -> Option<GGroundToneValues> {
    let (ink_colour, glass_colour, points) = (ink(spec), rgb(spec.glass), worst_points(spec));
    let ink = rgb(ink_colour);
    let holds = |veil: f64, alpha: f64, minimum: f64, white: f64| {
        points.iter().all(|point| {
            let under = laid([1.0; 3], white, laid(glass_colour, veil, *point));
            contrast(laid(ink, alpha, under), under) >= minimum
        })
    };
    let card = card_fill(spec);
    let holds_on_card = |veil: f64, alpha: f64, minimum: f64| {
        points.iter().all(|point| {
            let under = laid(
                rgb(card),
                card.alpha as f64,
                laid(glass_colour, veil, *point),
            );
            contrast(laid(ink, alpha, under), under) >= minimum
        })
    };
    let steps: Vec<f64> = (0..=100).map(|s| s as f64 / 100.0).collect();
    let (text, edge) = (glass::TEXT_MINIMUM as f64, glass::EDGE_MINIMUM as f64);
    let veil = *steps.iter().find(|&&v| {
        holds(v, 1.0, text, 0.0)
            && holds(v, glass::INK_SECONDARY_MAX as f64, text, 0.0)
            && holds(v, glass::INK_DISCRET_MAX as f64, edge, 0.0)
    })?;
    let first = |from: f32, minimum: f64| {
        steps
            .iter()
            .copied()
            .find(|&a| {
                a >= from as f64 - 1e-6
                    && holds(veil, a, minimum, 0.0)
                    && holds_on_card(veil, a, minimum)
            })
            .unwrap_or(1.0)
    };
    let (ink2, ink3) = (
        first(glass::INK_SECONDARY, text),
        first(glass::INK_DISCRET, edge),
    );
    let nominal = spec.kind.values().liquid as f64;
    let liquid = steps
        .iter()
        .rev()
        .copied()
        .find(|&w| w <= nominal + 1e-6 && holds(veil, 1.0, text, w))
        .unwrap_or(0.0);
    Some(GGroundToneValues {
        veil: veil as f32,
        ink: ink_colour,
        ink2: ink2 as f32,
        ink3: ink3 as f32,
        liquid: liquid as f32,
        shade: shade(spec),
    })
}

pub mod accent_rule {
    use crate::tokens::{GGroundMode, GRgba, palette};

    pub const STEP: f64 = 0.05;
    pub const INKS: [GRgba; 2] = [GRgba::hex(0xFFFFFF), palette::SLATE_900];

    pub const fn selected(mode: GGroundMode) -> f32 {
        match mode {
            GGroundMode::Light => 0.1,
            GGroundMode::Dark => 0.16,
        }
    }
}

fn mixed(a: Rgb, b: Rgb, amount: f64) -> Rgb {
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * amount)
}

fn to_bytes(c: Rgb) -> GRgba {
    let byte = |v: f64| (round_half_even(v * 255.0) / 255.0) as f32;
    GRgba {
        red: byte(c[0]),
        green: byte(c[1]),
        blue: byte(c[2]),
        alpha: 1.0,
    }
}

fn veiled_points(spec: &GGroundSpec, tone: &GGroundToneValues) -> Vec<Rgb> {
    let glass_colour = rgb(spec.glass);
    worst_points(spec)
        .into_iter()
        .map(|point| laid(glass_colour, tone.veil as f64, point))
        .collect()
}

pub fn accent_surfaces(spec: &GGroundSpec, tone: &GGroundToneValues) -> Vec<Rgb> {
    let (kind, glass_colour, card) = (spec.kind.values(), rgb(spec.glass), card_fill(spec));
    veiled_points(spec, tone)
        .into_iter()
        .flat_map(|veiled| {
            [
                veiled,
                laid(glass_colour, kind.thin as f64, veiled),
                laid(glass_colour, kind.regular as f64, veiled),
                laid(glass_colour, kind.thick as f64, veiled),
                laid(rgb(card), card.alpha as f64, veiled),
            ]
        })
        .collect()
}

pub fn accent_fills(spec: &GGroundSpec, tone: &GGroundToneValues, accent: GRgba) -> Vec<Rgb> {
    let a = rgb(accent);
    std::iter::once(a)
        .chain(
            veiled_points(spec, tone)
                .into_iter()
                .map(|veiled| laid(a, glass::CONTROL_PROMINENT as f64, veiled)),
        )
        .collect()
}

pub fn accent_tone(spec: &GGroundSpec, tone: &GGroundToneValues, accent: GRgba) -> GAccentTone {
    let (a, ink) = (rgb(accent), rgb(tone.ink));
    let surfaces = accent_surfaces(spec, tone);
    let text_minimum = glass::TEXT_MINIMUM as f64 - 1e-9;
    let steps = (1.0 / accent_rule::STEP).round() as usize;
    let text = (0..=steps)
        .map(|index| mixed(a, ink, (index as f64 * accent_rule::STEP).min(1.0)))
        .find(|candidate| {
            surfaces
                .iter()
                .all(|under| contrast(*candidate, *under) >= text_minimum)
        })
        .unwrap_or(ink);
    let fills = accent_fills(spec, tone, accent);
    let worst = |ink: GRgba| {
        fills
            .iter()
            .map(|fill| contrast(rgb(ink), *fill))
            .fold(f64::INFINITY, f64::min)
    };
    // The first of the inks wins a tie, as Python's `max` in `tools/tokens.py`.
    let on = accent_rule::INKS
        .into_iter()
        .fold(None::<(GRgba, f64)>, |best, ink| {
            let held = worst(ink);
            match best {
                Some((_, best_held)) if best_held >= held => best,
                _ => Some((ink, held)),
            }
        })
        .expect("two inks")
        .0;
    GAccentTone {
        accent: GRgba {
            alpha: 1.0,
            ..accent
        },
        accent_text: to_bytes(text),
        on_accent: on,
        selected: accent_rule::selected(spec.mode),
    }
}

pub fn accent_edge(spec: &GGroundSpec, tone: &GGroundToneValues, accent: GRgba) -> f64 {
    let a = rgb(accent);
    veiled_points(spec, tone)
        .into_iter()
        .map(|veiled| contrast(a, veiled))
        .fold(f64::INFINITY, f64::min)
}

pub fn on_accent_contrast(
    spec: &GGroundSpec,
    tone: &GGroundToneValues,
    accent: &GAccentTone,
) -> f64 {
    let on = rgb(accent.on_accent);
    accent_fills(spec, tone, accent.accent)
        .into_iter()
        .map(|fill| contrast(on, fill))
        .fold(f64::INFINITY, f64::min)
}
