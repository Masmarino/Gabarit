use gpui::{App, FontWeight, Hsla, SharedString, Styled, div, prelude::*, px};

use crate::theme::{GTextExt, hsla};
use crate::tokens::palette;

pub const TILE_RADIUS: f32 = 12.;

pub fn ground() -> Hsla {
    hsla(palette::GRAPHITE_950)
}

pub fn bar() -> Hsla {
    hsla(palette::GRAPHITE_900)
}

pub fn raised() -> Hsla {
    hsla(palette::GRAPHITE_850)
}

pub fn edge() -> Hsla {
    hsla(palette::GRAPHITE_700)
}

pub fn ink() -> Hsla {
    hsla(palette::GRAPHITE_100)
}

pub fn ink_2() -> Hsla {
    hsla(palette::GRAPHITE_300)
}

pub fn ink_3() -> Hsla {
    hsla(palette::GRAPHITE_400)
}

pub fn live() -> Hsla {
    hsla(palette::PATINA_400)
}

pub fn live_fill() -> Hsla {
    hsla(palette::PATINA_600)
}

pub fn cut() -> Hsla {
    hsla(palette::RED_400)
}

pub fn stop_fill() -> Hsla {
    hsla(palette::RED_600)
}

pub fn veil(opacity: f32) -> Hsla {
    hsla(palette::GRAPHITE_950.opacity(opacity))
}

pub(crate) fn one_line(
    text: impl Into<SharedString>,
    style: crate::tokens::GTextStyle,
    ink: Hsla,
    strong: bool,
) -> gpui::Div {
    div()
        .g_text(style)
        .when(strong, |line| line.font_weight(FontWeight::SEMIBOLD))
        .text_color(ink)
        .whitespace_nowrap()
        .overflow_hidden()
        .text_ellipsis()
        .child(text.into())
}

pub fn rim(_cx: &App) -> gpui::Div {
    div()
        .absolute()
        .inset_0()
        .rounded(px(TILE_RADIUS))
        .border_1()
        .border_color(edge())
}
