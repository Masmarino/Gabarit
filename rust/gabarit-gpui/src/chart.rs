//! Measures over time and at a glance (5.3): the chart, the columns, the gauge, the segmented bar, the legend's row and
//! the tile that opens a measure. The caller gives real values and how to write them; a missing value (`NaN`) breaks
//! the line instead of drawing a false one.

use std::f32::consts::PI;
use std::rc::Rc;

use gpui::{
    App, Bounds, ClickEvent, CursorStyle, ElementId, FontWeight, Hsla, InteractiveElement,
    IntoElement, MouseMoveEvent, ParentElement, PathBuilder, Pixels, RenderOnce, Role,
    SharedString, StatefulInteractiveElement, Styled, Window, canvas, div, linear_color_stop,
    linear_gradient, point, prelude::*, px, relative,
};

use crate::assets::icon;
use crate::hover::GHover as _;
use crate::keyboard::GReachable as _;
use crate::theme::{ActiveTheme, GTextExt, alpha, hsla};
use crate::tokens::{GRgba, radius, text};

/// The colours of the series, in their fixed order (told apart by colour-blind readers next to each other). A colour
/// follows what it measures, never its rank.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GChartColor {
    Blue,
    Orange,
    Aqua,
    Yellow,
    Magenta,
    Green,
    Violet,
    Red,
}

impl GChartColor {
    pub const ALL: [GChartColor; 8] = [
        GChartColor::Blue,
        GChartColor::Orange,
        GChartColor::Aqua,
        GChartColor::Yellow,
        GChartColor::Magenta,
        GChartColor::Green,
        GChartColor::Violet,
        GChartColor::Red,
    ];

    /// On a light ground, then on a dark one.
    const fn values(self) -> (u32, u32) {
        match self {
            GChartColor::Blue => (0x257DE0, 0x338CED),
            GChartColor::Orange => (0xF47230, 0xE76624),
            GChartColor::Aqua => (0x00B894, 0x00A888),
            GChartColor::Yellow => (0xF2A600, 0xD28E05),
            GChartColor::Magenta => (0xEE7FAC, 0xE24D8B),
            GChartColor::Green => (0x008A17, 0x0AAC23),
            GChartColor::Violet => (0x6A4CE2, 0x9887EF),
            GChartColor::Red => (0xEC4647, 0xEB6263),
        }
    }

    /// The colour on the theme's ground.
    pub fn on(self, cx: &App) -> Hsla {
        self.on_ground(cx.theme().is_dark())
    }

    /// The colour on a ground that does not follow the theme.
    pub fn on_ground(self, dark: bool) -> Hsla {
        let (light, on_dark) = self.values();
        hsla(GRgba::hex(if dark { on_dark } else { light }))
    }
}

/// The inks of a chart: the theme's, or white on what stays dark whatever the theme.
#[derive(Clone, Copy)]
struct Inks {
    text: Hsla,
    quiet: Hsla,
    line: Hsla,
    track: Hsla,
}

impl Inks {
    fn of(dark: bool, cx: &App) -> Self {
        if dark {
            use crate::theme::white;
            return Inks {
                text: white(0.92),
                quiet: white(0.6),
                line: white(0.1),
                track: white(0.14),
            };
        }
        let colors = &cx.theme().colors;
        Inks {
            text: colors.text_primary,
            quiet: colors.text_secondary,
            // Of the text's ink: they hold on a card of any ground, where a fixed grey would melt into it.
            line: alpha(colors.text_primary, 0.1),
            track: alpha(colors.text_primary, 0.12),
        }
    }
}

/// A series: its name, its colour, a value per abscissa (`NaN` where nothing was measured).
#[derive(Clone)]
pub struct GChartSeries {
    pub name: SharedString,
    pub color: GChartColor,
    pub values: Vec<f32>,
}

impl GChartSeries {
    pub fn new(name: impl Into<SharedString>, color: GChartColor, values: Vec<f32>) -> Self {
        GChartSeries {
            name: name.into(),
            color,
            values,
        }
    }
}

/// How several series share the chart.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Layout {
    #[default]
    Over,
    Stacked,
    /// The first rises from the middle, the second goes down from it.
    Mirrored,
}

/// The runs of drawable points of a series, in shares of the frame (0,0 at the bottom left): each run is a line without
/// a hole, with the bottom edge of its area.
fn runs(xs: &[f32], top: &[f32], bottom: &[f32]) -> Vec<Vec<(f32, f32, f32)>> {
    let mut runs = Vec::new();
    let mut run = Vec::new();
    for ((x, top), bottom) in xs.iter().zip(top).zip(bottom) {
        if x.is_finite() && top.is_finite() && bottom.is_finite() {
            run.push((*x, *top, *bottom));
        } else if !run.is_empty() {
            runs.push(std::mem::take(&mut run));
        }
    }
    if !run.is_empty() {
        runs.push(run);
    }
    runs
}

/// The step of the bars, their gap included.
const BAR: f32 = 3.;

/// The mean of the top and of the bottom in each of `count` moments; none where nothing was measured.
fn binned(
    xs: &[f32],
    top: &[f32],
    bottom: &[f32],
    count: usize,
) -> Vec<(Option<f32>, Option<f32>)> {
    let mut sums = vec![(0f32, 0f32, 0u32); count];
    for ((x, t), b) in xs.iter().zip(top).zip(bottom) {
        if t.is_nan() || b.is_nan() || !(0. ..=1.).contains(x) {
            continue;
        }
        let bin = &mut sums[((x * count as f32) as usize).min(count - 1)];
        *bin = (bin.0 + t, bin.1 + b, bin.2 + 1);
    }
    let mean = |s: f32, n: u32| (n > 0).then(|| s / n as f32);
    let mut bars: Vec<_> = sums
        .into_iter()
        .map(|(t, b, n)| (mean(t, n), mean(b, n)))
        .collect();
    // More bars than measures: a single empty one between two is only a rounding, not a hole.
    for k in 1..count.saturating_sub(1) {
        if bars[k].0.is_none() && bars[k - 1].0.is_some() && bars[k + 1].0.is_some() {
            bars[k] = bars[k - 1];
        }
    }
    bars
}

/// The edges (top, bottom) of each series in shares of the height.
fn edges(series: &[GChartSeries], max: f32, layout: Layout) -> Vec<(Vec<f32>, Vec<f32>)> {
    let max = max.max(f32::EPSILON);
    let share = |v: f32| {
        if v.is_nan() {
            v
        } else {
            (v / max).clamp(0., 1.)
        }
    };
    match layout {
        Layout::Over => series
            .iter()
            .map(|s| {
                (
                    s.values.iter().map(|v| share(*v)).collect(),
                    vec![0.; s.values.len()],
                )
            })
            .collect(),
        Layout::Stacked => {
            let mut under: Vec<f32> = Vec::new();
            series
                .iter()
                .map(|s| {
                    under.resize(s.values.len(), 0.);
                    let bottom = under.clone();
                    let top: Vec<f32> = s
                        .values
                        .iter()
                        .zip(&bottom)
                        .map(|(v, b)| {
                            // `min` would turn a hole into the top of the scale.
                            let sum = share(*v) + b;
                            if sum.is_nan() { sum } else { sum.min(1.) }
                        })
                        .collect();
                    under = top.clone();
                    (top, bottom)
                })
                .collect()
        }
        Layout::Mirrored => series
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let way = if i == 0 { 0.5 } else { -0.5 };
                (
                    s.values.iter().map(|v| 0.5 + share(*v) * way).collect(),
                    vec![0.5; s.values.len()],
                )
            })
            .collect(),
    }
}

/// The abscissa nearest to `x` that holds a value in at least one series.
fn nearest(xs: &[f32], series: &[GChartSeries], x: f32) -> Option<usize> {
    let measured = |i: usize| {
        series
            .iter()
            .any(|s| s.values.get(i).is_some_and(|v| v.is_finite()))
    };
    let found = (0..xs.len())
        .filter(|i| measured(*i))
        .min_by(|a, b| (xs[*a] - x).abs().total_cmp(&(xs[*b] - x).abs()))?;
    // Over a hole, nothing is said rather than a far value.
    ((xs[found] - x).abs() < 0.03).then_some(found)
}

/// A measure over time: up to three series on one scale, their grid, and under the pointer the time and the values.
#[derive(IntoElement)]
pub struct GChart {
    id: ElementId,
    label: SharedString,
    xs: Rc<Vec<f32>>,
    series: Rc<Vec<GChartSeries>>,
    max: f32,
    layout: Layout,
    ticks: Vec<(f32, SharedString)>,
    times: Vec<SharedString>,
    readout: Option<Readout>,
    height: f32,
    spark: bool,
    dark: bool,
    preview: Option<f32>,
    bars: bool,
}

#[derive(Clone)]
struct Readout {
    when: Rc<dyn Fn(f32) -> String>,
    value: Rc<dyn Fn(f32) -> String>,
}

impl GChart {
    /// `label`: what it shows, for a screen reader. `xs`: the abscissas, from 0 (left) to 1 (right). `max`: the value
    /// at the top.
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        xs: Vec<f32>,
        series: Vec<GChartSeries>,
        max: f32,
    ) -> Self {
        GChart {
            id: id.into(),
            label: label.into(),
            xs: Rc::new(xs),
            series: Rc::new(series),
            max,
            layout: Layout::Over,
            ticks: Vec::new(),
            times: Vec::new(),
            readout: None,
            height: 180.,
            spark: false,
            dark: false,
            preview: None,
            bars: false,
        }
    }

    /// A bare small line, without a grid nor a readout: in a tile.
    pub fn spark(mut self, height: f32) -> Self {
        self.spark = true;
        self.height = height;
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// Bars instead of a line: each one the mean of its moment. For what jumps (a load, a traffic), in a small frame.
    pub fn bars(mut self) -> Self {
        self.bars = true;
        self
    }

    /// The series add up (the parts of a whole).
    pub fn stacked(mut self) -> Self {
        self.layout = Layout::Stacked;
        self
    }

    /// Two series back to back: the first above the middle, the second below.
    pub fn mirrored(mut self) -> Self {
        self.layout = Layout::Mirrored;
        self
    }

    /// The grid's lines: their height (from 0 to 1) and what they are worth.
    pub fn ticks(mut self, ticks: Vec<(f32, SharedString)>) -> Self {
        self.ticks = ticks;
        self
    }

    /// The times under the chart, from left to right.
    pub fn times(mut self, times: Vec<SharedString>) -> Self {
        self.times = times;
        self
    }

    /// Under the pointer: the time of an abscissa, and how to write a value.
    pub fn readout(
        mut self,
        when: impl Fn(f32) -> String + 'static,
        value: impl Fn(f32) -> String + 'static,
    ) -> Self {
        self.readout = Some(Readout {
            when: Rc::new(when),
            value: Rc::new(value),
        });
        self
    }

    /// On a ground that stays dark whatever the theme.
    pub fn on_dark(mut self) -> Self {
        self.dark = true;
        self
    }

    /// For captures: the pointer at this abscissa.
    pub fn preview(mut self, at: Option<f32>) -> Self {
        self.preview = at;
        self
    }
}

impl RenderOnce for GChart {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let inks = Inks::of(self.dark, cx);
        let dark = self.dark || cx.theme().is_dark();
        let colors: Vec<Hsla> = self
            .series
            .iter()
            .map(|s| s.color.on_ground(dark))
            .collect();
        let bounds = window.use_keyed_state((self.id.clone(), "bounds"), cx, |_, _| {
            Bounds::<Pixels>::default()
        });
        let pointer = window.use_keyed_state((self.id.clone(), "pointer"), cx, |_, _| None::<f32>);
        let at = self.preview.or(*pointer.read(cx));
        let shown = self
            .readout
            .as_ref()
            .and_then(|_| at.and_then(|x| nearest(&self.xs, &self.series, x)));

        let edges = edges(&self.series, self.max, self.layout);
        let drawn: Vec<_> = edges
            .iter()
            .zip(&colors)
            .map(|((top, bottom), color)| (runs(&self.xs, top, bottom), *color))
            .collect();
        let bars = self.bars;
        let xs = self.xs.clone();
        let flat: Vec<_> = if bars { edges.clone() } else { Vec::new() };
        let inked = colors.clone();
        let spark = self.spark;
        let stacked = self.layout == Layout::Stacked;
        let mirrored = self.layout == Layout::Mirrored;
        let marks: Vec<(f32, f32, Hsla)> = shown
            .map(|i| {
                edges
                    .iter()
                    .zip(&colors)
                    .filter_map(|((top, _), c)| Some((*self.xs.get(i)?, *top.get(i)?, *c)))
                    .filter(|(_, y, _)| y.is_finite())
                    .collect()
            })
            .unwrap_or_default();
        let guide = shown.and_then(|i| self.xs.get(i).copied());

        let plot = canvas(
            move |b, _, cx| {
                bounds.update(cx, |kept, _| *kept = b);
            },
            move |b, _, window, _| {
                let (w, h) = (f32::from(b.size.width), f32::from(b.size.height));
                // The line's thickness stays within the frame.
                let place = |x: f32, y: f32| {
                    point(
                        b.origin.x + px(x * w),
                        b.origin.y + px(1. + (1. - y) * (h - 2.)),
                    )
                };
                if bars {
                    let count = ((w / BAR).floor() as usize).max(1);
                    for ((top, bottom), color) in flat.iter().zip(&inked) {
                        for (k, (t, u)) in binned(&xs, top, bottom, count).into_iter().enumerate() {
                            let (Some(t), Some(u)) = (t, u) else { continue };
                            let (a, z) = (place(0., t.max(u)).y, place(0., t.min(u)).y);
                            let tall = f32::from(z - a);
                            // At rest, a thin mark: measured, and nothing.
                            let tall = if tall < 0.75 { 0.75 } else { tall };
                            let x = b.origin.x + px(k as f32 * w / count as f32);
                            window.paint_quad(gpui::fill(
                                Bounds::new(point(x, a), gpui::size(px(BAR - 1.), px(tall))),
                                *color,
                            ));
                        }
                    }
                    return;
                }
                for (runs, color) in &drawn {
                    for run in runs {
                        let (Some(first), Some(last)) = (run.first(), run.last()) else {
                            continue;
                        };
                        if run.len() == 1 {
                            let mut dot = PathBuilder::stroke(px(2.));
                            dot.move_to(place(first.0, first.1));
                            dot.line_to(place(first.0, first.1) + point(px(1.5), px(0.)));
                            if let Ok(dot) = dot.build() {
                                window.paint_path(dot, *color);
                            }
                            continue;
                        }
                        let mut area = PathBuilder::fill();
                        area.move_to(place(first.0, first.2));
                        for (x, top, _) in run {
                            area.line_to(place(*x, *top));
                        }
                        for (x, _, bottom) in run.iter().rev() {
                            area.line_to(place(*x, *bottom));
                        }
                        area.line_to(place(last.0, last.2));
                        area.close();
                        if let Ok(area) = area.build() {
                            // Parts of a whole are solid; a lone line only has a light wash.
                            if stacked || mirrored {
                                window.paint_path(area, alpha(*color, 0.42));
                            } else {
                                window.paint_path(
                                    area,
                                    linear_gradient(
                                        180.,
                                        linear_color_stop(alpha(*color, 0.26), 0.),
                                        linear_color_stop(alpha(*color, 0.02), 1.),
                                    ),
                                );
                            }
                        }
                        let mut line = PathBuilder::stroke(px(if spark { 1.5 } else { 2. }));
                        line.move_to(place(first.0, first.1));
                        for (x, top, _) in &run[1..] {
                            line.line_to(place(*x, *top));
                        }
                        if let Ok(line) = line.build() {
                            window.paint_path(line, *color);
                        }
                    }
                }
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full();

        let mut frame = div()
            .id(self.id.clone())
            .role(Role::Image)
            .aria_label(self.label.clone())
            .relative()
            .w_full()
            .h(px(self.height));
        for (y, _) in self.ticks.iter().filter(|_| !spark) {
            frame = frame.child(
                div()
                    .absolute()
                    .left_0()
                    .w_full()
                    .h(px(1.))
                    .top(relative(1. - y.clamp(0., 1.)))
                    .bg(inks.line),
            );
        }
        frame = frame.child(plot);
        if let Some(x) = guide {
            frame = frame.child(
                div()
                    .absolute()
                    .top_0()
                    .h_full()
                    .w(px(1.))
                    .left(relative(x))
                    .bg(alpha(inks.text, 0.35)),
            );
        }
        for (x, y, color) in marks {
            frame = frame.child(
                div()
                    .absolute()
                    .left(relative(x))
                    .top(relative(1. - y))
                    .ml(px(-4.))
                    .mt(px(-4.))
                    .size(px(8.))
                    .rounded_full()
                    .bg(color)
                    .border_1()
                    .border_color(inks.text),
            );
        }
        if spark {
            return frame.into_any_element();
        }
        if let (Some(readout), Some(i)) = (&self.readout, shown) {
            frame = frame.child(bubble(&self.series, &colors, self.xs[i], i, readout, cx));
        }
        if self.readout.is_some() {
            let bounds = window.use_keyed_state((self.id.clone(), "bounds"), cx, |_, _| {
                Bounds::<Pixels>::default()
            });
            let left = pointer.clone();
            frame = frame
                .on_mouse_move(move |event: &MouseMoveEvent, _, cx| {
                    let b = *bounds.read(cx);
                    let x =
                        f32::from(event.position.x - b.origin.x) / f32::from(b.size.width).max(1.);
                    pointer.update(cx, |at, cx| {
                        *at = Some(x);
                        cx.notify();
                    });
                })
                .on_hover(move |inside, _, cx| {
                    if !inside {
                        left.update(cx, |at, cx| {
                            *at = None;
                            cx.notify();
                        });
                    }
                });
        }

        // The scale at the right, out of the lines' way.
        let scale = (!self.ticks.is_empty()).then(|| {
            div()
                .relative()
                .flex_none()
                .w(px(52.))
                .h(px(self.height))
                .children(self.ticks.into_iter().map(|(y, label)| {
                    div()
                        .absolute()
                        .left(px(8.))
                        .top(relative(1. - y.clamp(0., 1.)))
                        .mt(px(-7.))
                        .g_text(text::CAPTION_2)
                        .text_color(inks.quiet)
                        .whitespace_nowrap()
                        .child(label)
                }))
        });
        let margin = if scale.is_some() { 52. } else { 0. };
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(
                div()
                    .flex()
                    .child(div().flex_1().min_w_0().child(frame))
                    .children(scale),
            )
            .when(!self.times.is_empty(), |this| {
                this.child(
                    div()
                        .pr(px(margin))
                        .flex()
                        .justify_between()
                        .g_text(text::CAPTION_2)
                        .text_color(inks.quiet)
                        .children(self.times.into_iter().map(|t| div().child(t))),
                )
            })
            .into_any_element()
    }
}

/// The readout: the time, then each series' value. On the side of the pointer that has room.
fn bubble(
    series: &[GChartSeries],
    colors: &[Hsla],
    x: f32,
    index: usize,
    readout: &Readout,
    cx: &App,
) -> impl IntoElement {
    let theme = &cx.theme().colors;
    let mut bubble = div()
        .absolute()
        .top(px(6.))
        .px(px(10.))
        .py(px(7.))
        .flex()
        .flex_col()
        .gap(px(3.))
        .rounded(px(radius::MD))
        .bg(alpha(theme.background, 0.96))
        .border_1()
        .border_color(theme.border)
        .whitespace_nowrap()
        .child(
            div()
                .g_text(text::CAPTION_2)
                .text_color(theme.text_secondary)
                .child((readout.when)(x)),
        );
    bubble = if x < 0.5 {
        bubble.left(relative(x)).ml(px(10.))
    } else {
        bubble.right(relative(1. - x)).mr(px(10.))
    };
    for (s, color) in series.iter().zip(colors) {
        let value = s.values.get(index).copied().filter(|v| v.is_finite());
        let value = value.map_or_else(|| "—".to_owned(), |v| (readout.value)(v));
        bubble = bubble.child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .g_text(text::CAPTION)
                .child(div().size(px(7.)).rounded_full().bg(*color))
                .child(div().text_color(theme.text_secondary).child(s.name.clone()))
                .child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme.text_primary)
                        .child(value),
                ),
        );
    }
    bubble
}

/// Several like measures side by side (a processor's cores): a column each, from 0 to 1.
#[derive(IntoElement)]
pub struct GColumns {
    label: SharedString,
    values: Vec<f32>,
    color: GChartColor,
    height: f32,
    dark: bool,
}

impl GColumns {
    pub fn new(label: impl Into<SharedString>, values: Vec<f32>, color: GChartColor) -> Self {
        GColumns {
            label: label.into(),
            values,
            color,
            height: 56.,
            dark: false,
        }
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    pub fn on_dark(mut self) -> Self {
        self.dark = true;
        self
    }
}

impl RenderOnce for GColumns {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let inks = Inks::of(self.dark, cx);
        let color = self.color.on_ground(self.dark || cx.theme().is_dark());
        div()
            .id(SharedString::from(format!("columns-{}", self.label)))
            .role(Role::Image)
            .aria_label(self.label)
            .w_full()
            .h(px(self.height))
            .flex()
            .gap(px(3.))
            .children(self.values.into_iter().map(move |v| {
                let v = if v.is_finite() { v.clamp(0., 1.) } else { 0. };
                div()
                    .flex_1()
                    .h_full()
                    .flex()
                    .flex_col()
                    .justify_end()
                    .rounded(px(radius::XS))
                    .overflow_hidden()
                    .bg(inks.track)
                    .child(
                        div()
                            .w_full()
                            .h(relative(v))
                            .min_h(px(2.))
                            .rounded(px(radius::XS))
                            .bg(color),
                    )
            }))
    }
}

/// A share of a whole on a ring, its value and its name inside. Two or three side by side say a whole at a glance.
#[derive(IntoElement)]
pub struct GGauge {
    label: SharedString,
    parts: Vec<(f32, GChartColor)>,
    value: SharedString,
    size: f32,
    dark: bool,
}

impl GGauge {
    /// `share`: from 0 to 1.
    pub fn new(
        label: impl Into<SharedString>,
        share: f32,
        value: impl Into<SharedString>,
        color: GChartColor,
    ) -> Self {
        GGauge {
            label: label.into(),
            parts: vec![(share, color)],
            value: value.into(),
            size: 84.,
            dark: false,
        }
    }

    /// Several parts one after the other, each its colour.
    pub fn parts(mut self, parts: Vec<(f32, GChartColor)>) -> Self {
        self.parts = parts;
        self
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    pub fn on_dark(mut self) -> Self {
        self.dark = true;
        self
    }
}

/// Paints a ring in `b`: its track, then its parts from the top, clockwise.
fn ring(
    b: Bounds<Pixels>,
    thickness: f32,
    track: Hsla,
    parts: &[(f32, Hsla)],
    window: &mut Window,
) {
    let side = f32::from(b.size.width) - thickness;
    let mut draw = |from: f32, to: f32, color: Hsla| {
        let steps = (((to - from).abs() * 90.).ceil() as usize).max(2);
        let mut line = PathBuilder::stroke(px(thickness));
        for i in 0..=steps {
            let angle = (from + (to - from) * i as f32 / steps as f32) * 2. * PI - PI / 2.;
            let p = b.origin
                + point(
                    px(thickness / 2. + (0.5 + angle.cos() * 0.5) * side),
                    px(thickness / 2. + (0.5 + angle.sin() * 0.5) * side),
                );
            if i == 0 {
                line.move_to(p)
            } else {
                line.line_to(p)
            }
        }
        if let Ok(line) = line.build() {
            window.paint_path(line, color);
        }
    };
    draw(0., 1., track);
    let mut from = 0.;
    for (share, color) in parts {
        let to = (from + if share.is_finite() { share.max(0.) } else { 0. }).min(1.);
        if to > from {
            draw(from, to, *color);
        }
        from = to;
    }
}

impl RenderOnce for GGauge {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let inks = Inks::of(self.dark, cx);
        let dark = self.dark || cx.theme().is_dark();
        let parts: Vec<_> = self
            .parts
            .iter()
            .map(|(s, c)| (*s, c.on_ground(dark)))
            .collect();
        let (thickness, track) = ((self.size * 0.07).max(3.), inks.track);
        div()
            .id(SharedString::from(format!("gauge-{}", self.label)))
            .role(Role::Image)
            .aria_label(SharedString::from(format!(
                "{} : {}",
                self.label, self.value
            )))
            .flex_none()
            .relative()
            .size(px(self.size))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .child(
                canvas(
                    |_, _, _| {},
                    move |b, _, window, _| ring(b, thickness, track, &parts, window),
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            )
            .child(
                div()
                    .g_text(if self.size >= 72. {
                        text::HEADLINE
                    } else {
                        text::CALLOUT
                    })
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(inks.text)
                    .child(self.value),
            )
            .child(
                div()
                    .g_text(text::CAPTION_2)
                    .text_color(inks.quiet)
                    .child(self.label),
            )
    }
}

/// Many like shares as small rings (a processor's cores), wrapped on as many lines as they need.
#[derive(IntoElement)]
pub struct GRings {
    label: SharedString,
    shares: Vec<(f32, GChartColor)>,
    size: f32,
}

impl GRings {
    pub fn new(label: impl Into<SharedString>, shares: Vec<(f32, GChartColor)>) -> Self {
        GRings {
            label: label.into(),
            shares,
            size: 22.,
        }
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }
}

impl RenderOnce for GRings {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let inks = Inks::of(false, cx);
        let dark = cx.theme().is_dark();
        let size = self.size;
        div()
            .id(SharedString::from(format!("rings-{}", self.label)))
            .role(Role::Image)
            .aria_label(self.label)
            .w_full()
            .flex()
            .flex_wrap()
            .justify_center()
            .gap(px(8.))
            .children(self.shares.into_iter().map(move |(share, color)| {
                let (track, part) = (inks.track, [(share, color.on_ground(dark))]);
                canvas(
                    |_, _, _| {},
                    move |b, _, window, _| ring(b, 3.5, track, &part, window),
                )
                .flex_none()
                .size(px(size))
            }))
    }
}

/// A figure on its own: large, its name and its colour under it.
#[derive(IntoElement)]
pub struct GFigure {
    label: SharedString,
    value: SharedString,
    color: Option<GChartColor>,
}

impl GFigure {
    pub fn new(label: impl Into<SharedString>, value: impl Into<SharedString>) -> Self {
        GFigure {
            label: label.into(),
            value: value.into(),
            color: None,
        }
    }

    pub fn color(mut self, color: GChartColor) -> Self {
        self.color = Some(color);
        self
    }
}

impl RenderOnce for GFigure {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .items_center()
            .child(
                div()
                    .g_text(text::TITLE_3)
                    .text_color(colors.text_primary)
                    .whitespace_nowrap()
                    .child(self.value),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .g_text(text::CAPTION)
                    .text_color(colors.text_secondary)
                    .children(
                        self.color
                            .map(|c| div().size(px(7.)).rounded_full().bg(c.on(cx))),
                    )
                    .child(self.label),
            )
    }
}

/// A whole and its parts on one bar, what is left in the track's colour.
#[derive(IntoElement)]
pub struct GSegmentedBar {
    label: SharedString,
    parts: Vec<(f32, GChartColor)>,
    height: f32,
    dark: bool,
}

impl GSegmentedBar {
    /// `parts`: shares of the whole, from 0 to 1.
    pub fn new(label: impl Into<SharedString>, parts: Vec<(f32, GChartColor)>) -> Self {
        GSegmentedBar {
            label: label.into(),
            parts,
            height: 10.,
            dark: false,
        }
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    pub fn on_dark(mut self) -> Self {
        self.dark = true;
        self
    }
}

impl RenderOnce for GSegmentedBar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let inks = Inks::of(self.dark, cx);
        let dark = self.dark || cx.theme().is_dark();
        div()
            .id(SharedString::from(format!("bar-{}", self.label)))
            .role(Role::Image)
            .aria_label(self.label)
            .w_full()
            .h(px(self.height))
            .rounded_full()
            .overflow_hidden()
            .bg(inks.track)
            .flex()
            .gap(px(2.))
            .children(self.parts.into_iter().filter(|(share, _)| *share > 0.).map(
                move |(share, color)| {
                    div()
                        .h_full()
                        .flex_shrink(1.)
                        .w(relative(share.min(1.)))
                        .min_w(px(2.))
                        .rounded(px(2.))
                        .bg(color.on_ground(dark))
                },
            ))
    }
}

/// A row that names a value: its colour if it is drawn above, its name, what it is worth.
#[derive(IntoElement)]
pub struct GLegendRow {
    color: Option<GChartColor>,
    title: SharedString,
    value: SharedString,
    dense: bool,
}

impl GLegendRow {
    /// Close rows in small text, for a panel.
    pub fn dense(mut self) -> Self {
        self.dense = true;
        self
    }

    pub fn new(title: impl Into<SharedString>, value: impl Into<SharedString>) -> Self {
        GLegendRow {
            color: None,
            title: title.into(),
            value: value.into(),
            dense: false,
        }
    }

    pub fn color(mut self, color: GChartColor) -> Self {
        self.color = Some(color);
        self
    }
}

impl RenderOnce for GLegendRow {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        div()
            .w_full()
            .min_h(px(if self.dense { 19. } else { 24. }))
            .flex()
            .items_center()
            .gap(px(8.))
            .g_text(if self.dense {
                text::CAPTION
            } else {
                text::CALLOUT
            })
            .children(
                self.color
                    .map(|c| div().flex_none().size(px(8.)).rounded_full().bg(c.on(cx))),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_color(colors.text_secondary)
                    .child(self.title),
            )
            .child(
                div()
                    .flex_none()
                    .text_color(colors.text_primary)
                    .child(self.value),
            )
    }
}

/// What takes the most: a picture, a name, its share on a thin bar, and what it is worth.
#[derive(IntoElement)]
pub struct GUsageRow {
    lead: gpui::AnyElement,
    title: SharedString,
    value: SharedString,
    share: Option<(f32, GChartColor)>,
    dense: bool,
}

impl GUsageRow {
    /// Close rows in small text, for a panel.
    pub fn dense(mut self) -> Self {
        self.dense = true;
        self
    }

    /// `lead`: its icon, in a square of 18 points.
    pub fn new(
        lead: impl IntoElement,
        title: impl Into<SharedString>,
        value: impl Into<SharedString>,
    ) -> Self {
        GUsageRow {
            lead: lead.into_any_element(),
            title: title.into(),
            value: value.into(),
            share: None,
            dense: false,
        }
    }

    /// Its part of what the first one takes, from 0 to 1.
    pub fn share(mut self, share: f32, color: GChartColor) -> Self {
        self.share = Some((share, color));
        self
    }
}

impl RenderOnce for GUsageRow {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let bar = self.share.map(|(share, color)| {
            GSegmentedBar::new(self.title.clone(), vec![(share, color)]).height(4.)
        });
        div()
            .w_full()
            .min_h(px(if self.dense { 22. } else { 28. }))
            .flex()
            .items_center()
            .gap(px(8.))
            .g_text(if self.dense {
                text::CAPTION
            } else {
                text::CALLOUT
            })
            .child(
                div()
                    .flex_none()
                    .size(px(18.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(self.lead),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_color(colors.text_primary)
                    .child(self.title),
            )
            .children(bar.map(|b| div().flex_none().w(px(64.)).child(b)))
            .child(
                div()
                    .flex_none()
                    .min_w(px(64.))
                    .flex()
                    .justify_end()
                    .text_color(colors.text_secondary)
                    .child(self.value),
            )
    }
}

type Click = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// A measure in a list or a grid: its icon, its name, its value, its last minutes. It opens the measure.
#[derive(IntoElement)]
pub struct GMetricTile {
    id: ElementId,
    icon: &'static str,
    title: SharedString,
    value: SharedString,
    detail: Option<SharedString>,
    color: GChartColor,
    chart: Option<GChart>,
    selected: bool,
    dark: bool,
    click: Option<Click>,
}

impl GMetricTile {
    pub fn new(
        id: impl Into<ElementId>,
        icon: &'static str,
        title: impl Into<SharedString>,
        value: impl Into<SharedString>,
        color: GChartColor,
    ) -> Self {
        GMetricTile {
            id: id.into(),
            icon,
            title: title.into(),
            value: value.into(),
            detail: None,
            color,
            chart: None,
            selected: false,
            dark: false,
            click: None,
        }
    }

    pub fn detail(mut self, detail: impl Into<SharedString>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    /// Its last minutes, as a small line.
    pub fn chart(mut self, chart: GChart) -> Self {
        self.chart = Some(chart);
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn on_dark(mut self) -> Self {
        self.dark = true;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for GMetricTile {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let inks = Inks::of(self.dark, cx);
        let colors = cx.theme().colors;
        let color = self.color.on_ground(self.dark || cx.theme().is_dark());
        let name = SharedString::from(format!("{} : {}", self.title, self.value));
        let dark = self.dark;
        div()
            .id(self.id)
            .aria_label(name)
            .w_full()
            .min_w_0()
            .px(px(if dark { 10. } else { 12. }))
            .py(px(if dark { 7. } else { 10. }))
            .flex()
            .flex_col()
            .gap(px(if dark { 3. } else { 6. }))
            .rounded(px(radius::GLASS))
            .when(dark, |this| this.bg(crate::theme::white(0.06)))
            .when(self.selected, |this| this.bg(colors.selected_fill))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(icon(self.icon, px(14.), color))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .g_text(if dark { text::CAPTION_2 } else { text::CALLOUT })
                            .text_color(if dark { inks.quiet } else { inks.text })
                            .child(self.title),
                    )
                    .child(
                        div()
                            .flex_none()
                            .g_text(if dark { text::CAPTION } else { text::CALLOUT })
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(inks.text)
                            .child(self.value),
                    ),
            )
            .children(self.chart)
            .children(self.detail.map(|d| {
                div()
                    .truncate()
                    .g_text(text::CAPTION_2)
                    .text_color(inks.quiet)
                    .child(d)
            }))
            .when_some(self.click, |this, click| {
                let this = this
                    .role(Role::Button)
                    .aria_selected(self.selected)
                    .reachable(cx)
                    .cursor(CursorStyle::PointingHand)
                    .on_click(move |event, window, cx| click(event, window, cx));
                match (self.selected, dark) {
                    (true, _) => this,
                    (_, true) => this.hover_veil_of(crate::theme::white(0.12)),
                    _ => this.hover_veil(cx),
                }
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOLE: f32 = f32::NAN;

    #[test]
    fn a_hole_breaks_the_line() {
        let xs = [0., 0.25, 0.5, 0.75, 1.];
        let top = [0.1, 0.2, HOLE, 0.4, 0.5];
        let runs = runs(&xs, &top, &[0.; 5]);
        assert_eq!(runs.len(), 2);
        assert_eq!((runs[0].len(), runs[1][0].0), (2, 0.75));
    }

    #[test]
    fn the_series_add_up_or_stand_back_to_back() {
        let s = |v: f32| GChartSeries::new("", GChartColor::Blue, vec![v, HOLE]);
        let stacked = edges(&[s(30.), s(20.)], 100., Layout::Stacked);
        assert_eq!(
            (stacked[0].0[0], stacked[1].1[0], stacked[1].0[0]),
            (0.3, 0.3, 0.5)
        );
        assert!(stacked[1].0[1].is_nan());
        let mirrored = edges(&[s(100.), s(50.)], 100., Layout::Mirrored);
        assert_eq!((mirrored[0].0[0], mirrored[1].0[0]), (1., 0.25));
        // Beyond the scale: cut, not drawn outside.
        assert_eq!(edges(&[s(400.)], 100., Layout::Over)[0].0[0], 1.);
    }

    #[test]
    fn the_readout_says_nothing_over_a_hole() {
        let xs = [0., 0.01, 0.5, 0.99, 1.];
        let s = [GChartSeries::new(
            "",
            GChartColor::Blue,
            vec![1., 2., HOLE, 3., 4.],
        )];
        assert_eq!(nearest(&xs, &s, 0.012), Some(1));
        assert_eq!(nearest(&xs, &s, 0.5), None);
        assert_eq!(nearest(&xs, &s, 1.02), Some(4));
    }

    #[test]
    fn the_bars_are_means_and_leave_the_holes() {
        let xs = [0., 0.1, 0.3, 0.9, 1.];
        let top = [0.2, 0.4, 0.6, HOLE, 0.8];
        let bars = binned(&xs, &top, &[0.; 5], 4);
        assert!((bars[0].0.unwrap() - 0.3).abs() < 1e-6);
        assert_eq!(
            (bars[1].0, bars[2].0, bars[3].0),
            (Some(0.6), Some(0.6), Some(0.8))
        );
        let bars = binned(&[0., 0.05, 0.95], &[0.5; 3], &[0.; 3], 10);
        assert!(
            bars[1..9].iter().all(|b| b.0.is_none()),
            "a real hole stays one"
        );
    }
}
