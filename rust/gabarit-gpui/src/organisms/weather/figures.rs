use gpui::{
    App, Hsla, IntoElement, ParentElement, PathBuilder, RenderOnce, SharedString, Styled, Window,
    canvas, div, linear_color_stop, linear_gradient, point, px, relative,
};

use super::GSky;
use crate::corners::{self, GCorners};
use crate::glass::{GGlassDensity, GMaterial, panel};
use crate::theme::{ActiveTheme, GTextExt, alpha, hsla};
use crate::tokens::{GRgba, radius, text};

const TRACK: f32 = 5.;
const KNOB: f32 = 11.;
/// The harm of the sun, from none to extreme.
const HARM: [u32; 5] = [0x53B56A, 0xF0C53A, 0xEE8434, 0xD5455B, 0x8C55C9];

/// Where a measure stands. Shares go from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GWeatherGauge {
    Level(f32),
    /// The same, in the colour of water.
    Water(f32),
    /// On the scale of the harm of the sun.
    Harm(f32),
    /// The sun between its rise and its set in the day, and the time it is.
    Daylight {
        rise: f32,
        set: f32,
        now: Option<f32>,
    },
    /// Where the wind blows to, in degrees from the north.
    Wind(f32),
}

pub struct GWeatherFigure {
    title: SharedString,
    value: SharedString,
    note: SharedString,
    gauge: Option<GWeatherGauge>,
}

impl GWeatherFigure {
    pub fn new(
        title: impl Into<SharedString>,
        value: impl Into<SharedString>,
        note: impl Into<SharedString>,
    ) -> Self {
        GWeatherFigure {
            title: title.into(),
            value: value.into(),
            note: note.into(),
            gauge: None,
        }
    }

    pub fn gauge(mut self, gauge: GWeatherGauge) -> Self {
        self.gauge = Some(gauge);
        self
    }
}

/// Measures in a grid: each one on its card, with a word and a gauge to understand it.
#[derive(IntoElement)]
pub struct GWeatherFigures {
    figures: Vec<GWeatherFigure>,
    columns: usize,
}

impl GWeatherFigures {
    pub fn new(figures: Vec<GWeatherFigure>, columns: usize) -> Self {
        GWeatherFigures {
            figures,
            columns: columns.max(1),
        }
    }
}

fn track() -> gpui::Div {
    div().relative().w_full().h(px(TRACK)).flex()
}

fn knob(share: f32, ink: Hsla) -> gpui::Div {
    div()
        .absolute()
        .top(px((TRACK - KNOB) / 2.))
        .left(relative(share))
        .ml(px(-KNOB * share))
        .size(px(KNOB))
        .rounded_full()
        .bg(gpui::white())
        .border_2()
        .border_color(ink)
}

fn level(share: f32, color: Hsla, rest: Hsla) -> gpui::Div {
    let round = px(TRACK / 2.);
    track()
        .rounded(round)
        .bg(rest)
        .child(div().h_full().w(relative(share)).rounded(round).bg(color))
}

fn compass(angle: f32, ink: Hsla, secondary: Hsla) -> impl IntoElement {
    const SIZE: f32 = 38.;
    div()
        .absolute()
        .top(px(12.))
        .right(px(12.))
        .size(px(SIZE))
        .rounded_full()
        .bg(alpha(ink, 0.05))
        .child(
            canvas(
                |_, _, _| {},
                move |bounds, _, window, _| {
                    let center = bounds.center();
                    let at = |turn: f32, x: f32, y: f32| {
                        let (sin, cos) = turn.to_radians().sin_cos();
                        point(
                            center.x + px(x * cos - y * sin),
                            center.y + px(x * sin + y * cos),
                        )
                    };
                    for turn in [0., 90., 180., 270.] {
                        let mut tick = PathBuilder::stroke(px(1.4));
                        tick.move_to(at(turn, 0., -16.));
                        tick.line_to(at(turn, 0., -13.));
                        if let Ok(tick) = tick.build() {
                            window.paint_path(tick, secondary);
                        }
                    }
                    let mut arrow = PathBuilder::fill();
                    arrow.move_to(at(angle, 0., -10.));
                    for (x, y) in [(5.4, 7.5), (0., 3.8), (-5.4, 7.5)] {
                        arrow.line_to(at(angle, x, y));
                    }
                    arrow.close();
                    if let Ok(arrow) = arrow.build() {
                        window.paint_path(arrow, ink);
                    }
                },
            )
            .size_full(),
        )
}

fn gauge(gauge: GWeatherGauge, cx: &App) -> gpui::AnyElement {
    let dark = cx.theme().is_dark();
    let (ink, secondary) = (
        cx.theme().colors.text_primary,
        cx.theme().colors.text_secondary,
    );
    let rest = alpha(ink, 0.1);
    let share = |share: f32| share.clamp(0., 1.);
    match gauge {
        GWeatherGauge::Level(part) => level(share(part), secondary, rest).into_any_element(),
        GWeatherGauge::Water(part) => {
            level(share(part), hsla(GSky::Rain.band(dark)), rest).into_any_element()
        }
        GWeatherGauge::Harm(part) => {
            let count = HARM.len() - 1;
            let steps = (0..count).map(move |at| {
                let color = |at: usize| hsla(GRgba::hex(HARM[at]));
                div()
                    .flex_1()
                    .h_full()
                    .corners(corners::in_row(at, count, TRACK / 2.))
                    .bg(linear_gradient(
                        90.,
                        linear_color_stop(color(at), 0.),
                        linear_color_stop(color(at + 1), 1.),
                    ))
            });
            track()
                .children(steps)
                .child(knob(share(part), ink))
                .into_any_element()
        }
        GWeatherGauge::Daylight { rise, set, now } => {
            let (rise, set) = (share(rise), share(set).max(share(rise)));
            let part = |at: usize, width: f32, sky: GSky| {
                div()
                    .h_full()
                    .w(relative(width))
                    .corners(corners::in_row(at, 3, TRACK / 2.))
                    .bg(hsla(sky.band(dark)))
            };
            track()
                .child(part(0, rise, GSky::Night))
                .child(part(1, set - rise, GSky::Sun))
                .child(part(2, 1. - set, GSky::Night))
                .children(now.map(|now| knob(share(now), ink)))
                .into_any_element()
        }
        GWeatherGauge::Wind(angle) => compass(angle, ink, secondary).into_any_element(),
    }
}

impl RenderOnce for GWeatherFigures {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let secondary = cx.theme().colors.text_secondary;
        let columns = self.columns;
        let mut figures = self.figures.into_iter().peekable();
        let mut rows = Vec::new();
        while figures.peek().is_some() {
            let mut row: Vec<Option<GWeatherFigure>> =
                figures.by_ref().take(columns).map(Some).collect();
            row.resize_with(columns, || None);
            let cells = row.into_iter().map(|figure| {
                let cell = || div().flex_1().min_w_0();
                let Some(figure) = figure else {
                    return cell().into_any_element();
                };
                let material = GMaterial::content(GGlassDensity::Regular);
                panel(material, radius::GLASS, cx)
                    .relative()
                    .flex_1()
                    .min_w_0()
                    .px(px(14.))
                    .pt(px(12.))
                    .pb(px(14.))
                    .g_text(text::BODY)
                    .text_size(px(12.))
                    .child(div().text_color(secondary).child(figure.title))
                    .child(
                        div()
                            .pt(px(3.))
                            .g_text(text::TITLE)
                            .text_size(px(17.))
                            .line_height(px(22.))
                            .whitespace_nowrap()
                            .child(figure.value),
                    )
                    .child(div().truncate().text_color(secondary).child(figure.note))
                    .children(figure.gauge.map(|kind| {
                        let wind = matches!(kind, GWeatherGauge::Wind(_));
                        let drawn = gauge(kind, cx);
                        match wind {
                            true => drawn,
                            false => div().pt(px(11.)).child(drawn).into_any_element(),
                        }
                    }))
                    .into_any_element()
            });
            rows.push(div().flex().gap(px(10.)).children(cells));
        }
        div().flex().flex_col().gap(px(10.)).children(rows)
    }
}
