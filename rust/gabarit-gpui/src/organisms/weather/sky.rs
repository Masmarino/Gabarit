use gpui::{
    App, Hsla, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div,
    linear_color_stop, linear_gradient, px,
};

use crate::corners::{self, GCorners};
use crate::theme::{ActiveTheme, alpha, hsla};
use crate::tokens::GRgba;

/// The sky of a weather symbol, by its name on Apple platforms (`cloud.rain.fill`): one colour each, the same everywhere.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GSky {
    Sun,
    Bright,
    Cloud,
    Fog,
    Rain,
    Snow,
    Storm,
    Night,
}

impl GSky {
    pub const ALL: [GSky; 8] = [
        GSky::Sun,
        GSky::Bright,
        GSky::Cloud,
        GSky::Fog,
        GSky::Rain,
        GSky::Snow,
        GSky::Storm,
        GSky::Night,
    ];

    pub fn of(symbol: &str) -> Self {
        let has = |part: &str| symbol.contains(part);
        match () {
            _ if has("bolt") => GSky::Storm,
            _ if has("snow") => GSky::Snow,
            _ if has("rain") || has("drizzle") => GSky::Rain,
            _ if has("fog") => GSky::Fog,
            _ if has("moon") => GSky::Night,
            _ if has("cloud.sun") => GSky::Bright,
            _ if has("sun") => GSky::Sun,
            _ => GSky::Cloud,
        }
    }

    /// A segment of a ribbon.
    pub fn band(self, dark: bool) -> GRgba {
        GRgba::hex(match (self, dark) {
            (GSky::Sun, false) => 0xF8BB3D,
            (GSky::Bright, false) => 0xF4D382,
            (GSky::Cloud, false) => 0xB7C3D3,
            (GSky::Fog, false) => 0xCBD1DA,
            (GSky::Rain, false) => 0x5D9FE6,
            (GSky::Snow, false) => 0xA5D2F5,
            (GSky::Storm, false) => 0x7A6FD0,
            (GSky::Night, false) => 0x8088CC,
            (GSky::Sun, true) => 0xE0A22C,
            (GSky::Bright, true) => 0xA98A3C,
            (GSky::Cloud, true) => 0x5A6578,
            (GSky::Fog, true) => 0x6A717E,
            (GSky::Rain, true) => 0x4A8BD4,
            (GSky::Snow, true) => 0x7FB4DE,
            (GSky::Storm, true) => 0x6F63C4,
            (GSky::Night, true) => 0x4D5390,
        })
    }

    /// The top of a page, that ink stays readable on.
    pub fn wash(self, dark: bool) -> GRgba {
        GRgba::hex(match (self, dark) {
            (GSky::Sun, false) => 0xFFD98A,
            (GSky::Bright, false) => 0xFBE6B4,
            (GSky::Cloud | GSky::Fog, false) => 0xC3D0E2,
            (GSky::Rain, false) => 0x9FC4EE,
            (GSky::Snow, false) => 0xC4E1F8,
            (GSky::Storm, false) => 0xC6C0EC,
            (GSky::Night, false) => 0xCBCDF0,
            (GSky::Sun, true) => 0x5A4212,
            (GSky::Bright, true) => 0x453A20,
            (GSky::Cloud | GSky::Fog, true) => 0x2C3646,
            (GSky::Rain, true) => 0x173A63,
            (GSky::Snow, true) => 0x24405A,
            (GSky::Storm, true) => 0x322B5C,
            (GSky::Night, true) => 0x272A54,
        })
    }
}

/// The sky at the top of a page, fading into its ground. Laid behind the content of a `relative` parent.
#[derive(IntoElement)]
pub struct GSkyGround {
    symbol: SharedString,
    height: f32,
    radius: f32,
}

impl GSkyGround {
    pub fn new(symbol: impl Into<SharedString>, height: f32) -> Self {
        GSkyGround {
            symbol: symbol.into(),
            height,
            radius: 0.,
        }
    }

    /// The radius of the panel it touches the top of.
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }
}

impl RenderOnce for GSkyGround {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let wash = hsla(GSky::of(&self.symbol).wash(cx.theme().is_dark()));
        div()
            .absolute()
            .top_0()
            .left_0()
            .w_full()
            .h(px(self.height))
            .corners(corners::top(self.radius))
            .bg(linear_gradient(
                180.,
                linear_color_stop(wash, 0.),
                linear_color_stop(alpha(wash, 0.), 1.),
            ))
    }
}

/// The sky hour after hour, or part after part: a segment for each symbol.
#[derive(IntoElement)]
pub struct GSkyRibbon {
    symbols: Vec<SharedString>,
    height: f32,
}

impl GSkyRibbon {
    pub fn new(symbols: Vec<SharedString>, height: f32) -> Self {
        GSkyRibbon { symbols, height }
    }
}

impl RenderOnce for GSkyRibbon {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let dark = cx.theme().is_dark();
        let (count, radius) = (self.symbols.len(), self.height / 2.);
        let segments = self.symbols.into_iter().enumerate().map(move |(at, sky)| {
            let color: Hsla = hsla(GSky::of(&sky).band(dark));
            div()
                .flex_1()
                .h_full()
                .corners(corners::in_row(at, count, radius))
                .bg(color)
        });
        div()
            .w_full()
            .h(px(self.height))
            .flex()
            .gap(px(2.))
            .children(segments)
    }
}
