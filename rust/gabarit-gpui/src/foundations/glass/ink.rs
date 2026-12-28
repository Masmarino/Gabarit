use gpui::{App, Hsla};

use super::material::GMaterial;
use crate::theme::{ActiveTheme, alpha, hsla, mix};
use crate::tokens::{glass, palette};
use crate::tone::{contrast, laid, worst_points};

const HOVER: f32 = 0.09;
const HOVER_EDGE: f32 = 0.34;
const HOVER_MARGIN: f64 = 0.02;
const WHITE: Rgb = [1.; 3];
const TEXT_MINIMUM: f64 = glass::TEXT_MINIMUM as f64;

type Rgb = [f64; 3];

fn rgb(color: Hsla) -> Rgb {
    let c = color.to_rgb();
    [c.r as f64, c.g as f64, c.b as f64]
}

fn opaque_ink(cx: &App) -> Hsla {
    Hsla {
        a: 1.,
        ..cx.theme().colors.ink
    }
}

/// The colours a glass can have at the ground's worst points, `liquid` being its share of the liquid glass's white.
fn worst_glasses(liquid: f32, cx: &App) -> Vec<Rgb> {
    let theme = cx.theme();
    let glass = rgb(theme.glass_color());
    worst_points(&theme.ground)
        .into_iter()
        .map(|point| {
            laid(
                WHITE,
                (theme.tone.liquid * liquid) as f64,
                laid(glass, theme.tone.veil as f64, point),
            )
        })
        .collect()
}

fn reads_on(text: Rgb, glasses: &[Rgb], minimum: f64) -> bool {
    glasses
        .iter()
        .all(|glass| contrast(text, *glass) >= minimum)
}

pub fn press_light(cx: &App) -> f32 {
    let ink = rgb(cx.theme().colors.ink);
    let glasses = worst_glasses(1., cx);
    let steps = (glass::CONTROL_PRESS_LIGHT * 100.).round() as i32;
    (0..=steps)
        .rev()
        .map(|step| step as f32 / 100.)
        .find(|white| {
            glasses
                .iter()
                .all(|glass| contrast(ink, laid(WHITE, *white as f64, *glass)) >= TEXT_MINIMUM)
        })
        .unwrap_or(0.)
}

pub fn legible_on_glass(color: Hsla, liquid: f32, tint: Option<Hsla>, cx: &App) -> Hsla {
    let mut fills = worst_glasses(liquid, cx);
    if let Some(tint) = tint {
        for fill in &mut fills {
            *fill = laid(rgb(tint), tint.to_rgb().a as f64, *fill);
        }
    }
    let ink = opaque_ink(cx);
    (0..=20)
        .map(|step| mix(color, ink, step as f32 / 20.))
        .find(|candidate| reads_on(rgb(*candidate), &fills, TEXT_MINIMUM))
        .unwrap_or(ink)
}

pub fn thin_glass_ink(cx: &App) -> Hsla {
    let ink = opaque_ink(cx);
    let glasses = worst_glasses(0.5, cx);
    let from = (cx.theme().colors.ink_2.a * 100.).round() as i32;
    let opacity = (from..=100)
        .map(|step| step as f32 / 100.)
        .find(|opacity| {
            glasses.iter().all(|glass| {
                contrast(laid(rgb(ink), *opacity as f64, *glass), *glass) >= TEXT_MINIMUM
            })
        })
        .unwrap_or(1.);
    alpha(ink, opacity)
}

pub fn hover_light(cx: &App) -> Hsla {
    let ink = rgb(cx.theme().colors.ink);
    let mut glasses = worst_glasses(1., cx);
    glasses.extend(worst_glasses(0.5, cx));
    let mut veil = HOVER;
    while veil > 0.
        && glasses.iter().any(|glass| {
            contrast(ink, laid(ink, veil as f64, *glass)) < TEXT_MINIMUM + HOVER_MARGIN
        })
    {
        veil -= 0.01;
    }
    alpha(cx.theme().colors.ink, veil.max(0.))
}

pub fn hover_edge(cx: &App) -> Hsla {
    alpha(cx.theme().colors.ink, HOVER_EDGE)
}

fn worst_contrast(text: Hsla, tint: Hsla, cx: &App) -> f64 {
    let tint = rgb(tint);
    worst_glasses(1., cx)
        .into_iter()
        .map(|glass| laid(tint, glass::CONTROL_PROMINENT as f64, glass))
        .map(|fill| contrast(rgb(text), fill))
        .fold(f64::INFINITY, f64::min)
}

fn tinted_glass(tint: Hsla, darker: &[Hsla], cx: &App) -> (GMaterial, Hsla) {
    let white = gpui::white();
    let dark = hsla(palette::GRAPHITE_1000);
    let holds_white = |tint: &Hsla| worst_contrast(white, *tint, cx) >= TEXT_MINIMUM;
    if let Some(tint) = [tint]
        .into_iter()
        .chain(darker.iter().copied())
        .find(holds_white)
    {
        return (GMaterial::tinted(tint), white);
    }
    let text = if worst_contrast(white, tint, cx) > worst_contrast(dark, tint, cx) {
        white
    } else {
        dark
    };
    (GMaterial::tinted(tint), text)
}

pub fn accent_glass(cx: &App) -> (GMaterial, Hsla) {
    let theme = cx.theme();
    let colors = theme.colors;
    match theme.on_accent() {
        Some(ink) => (GMaterial::tinted(colors.accent), ink),
        None => tinted_glass(
            colors.accent,
            &[hsla(palette::RUST_500), hsla(palette::RUST_600)],
            cx,
        ),
    }
}

pub fn ink_glass(cx: &App) -> (GMaterial, Hsla) {
    let theme = cx.theme();
    let primary = theme.colors.primary;
    match theme.on_accent() {
        Some(ink) => (GMaterial::tinted(primary), ink),
        None => tinted_glass(primary, &[], cx),
    }
}
