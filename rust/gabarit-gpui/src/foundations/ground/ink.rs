use gpui::{App, Hsla};

use crate::theme::{ActiveTheme, hsla, mix};
use crate::tokens::GGlassKind;

fn hex(color: Hsla) -> u32 {
    let c = color.to_rgb();
    let byte = |v: f32| (v.clamp(0., 1.) * 255.).round() as u32;
    (byte(c.r) << 16) | (byte(c.g) << 8) | byte(c.b)
}

pub fn surface(cx: &App) -> u32 {
    hex(hsla(cx.theme().ground.stops[0]))
}

/// The ground as it is seen under its veil, in one colour: for what hides a picture with an edge of the ground.
pub fn seen(cx: &App) -> Hsla {
    let theme = cx.theme();
    if theme.ground.kind == GGlassKind::Tinted {
        theme.glass_base()
    } else {
        gpui::rgb(surface(cx)).into()
    }
}

pub fn ends(cx: &App) -> (u32, u32) {
    let stops = &cx.theme().ground.stops;
    (hex(hsla(stops[0])), hex(hsla(stops[stops.len() - 1])))
}

pub fn opaque_ink(ink: Hsla, surface: u32) -> u32 {
    let under: Hsla = gpui::rgb(surface).into();
    hex(mix(under, Hsla { a: 1., ..ink }, ink.a))
}
