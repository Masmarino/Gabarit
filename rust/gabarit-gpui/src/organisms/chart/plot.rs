use super::color::Inks;
use super::paint::{Look, Shape, paint_bars, paint_run};
use super::readout::bubble;
use super::series::{GChartSeries, Layout, edges, nearest, runs};
use crate::theme::{ActiveTheme, GTextExt, alpha};
use crate::tokens::text;
use gpui::{
    App, Bounds, ElementId, Hsla, InteractiveElement, IntoElement, MouseMoveEvent, ParentElement,
    Pixels, Point, RenderOnce, Role, SharedString, StatefulInteractiveElement, Styled, Window,
    canvas, div, point, prelude::*, px, relative,
};
use std::rc::Rc;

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
pub(super) struct Readout {
    pub(super) when: Rc<dyn Fn(f32) -> String>,
    pub(super) value: Rc<dyn Fn(f32) -> String>,
}

impl GChart {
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

    pub fn spark(mut self, height: f32) -> Self {
        self.spark = true;
        self.height = height;
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    pub fn bars(mut self) -> Self {
        self.bars = true;
        self
    }

    pub fn stacked(mut self) -> Self {
        self.layout = Layout::Stacked;
        self
    }

    pub fn mirrored(mut self) -> Self {
        self.layout = Layout::Mirrored;
        self
    }

    pub fn ticks(mut self, ticks: Vec<(f32, SharedString)>) -> Self {
        self.ticks = ticks;
        self
    }

    pub fn times(mut self, times: Vec<SharedString>) -> Self {
        self.times = times;
        self
    }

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

    pub fn on_dark(mut self) -> Self {
        self.dark = true;
        self
    }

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
        let spark = self.spark;
        let shape = if self.bars {
            Shape::Bars {
                edges: edges.clone(),
                colors: colors.clone(),
            }
        } else {
            Shape::Curves {
                runs: edges
                    .iter()
                    .zip(&colors)
                    .map(|((top, bottom), color)| (runs(&self.xs, top, bottom), *color))
                    .collect(),
                look: Look {
                    stroke: if spark { 1.5 } else { 2. },
                    flat: self.layout != Layout::Over,
                },
            }
        };
        let xs = self.xs.clone();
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

        let laid = bounds.clone();
        let plot = canvas(
            move |b, _, cx| {
                laid.update(cx, |kept, _| *kept = b);
            },
            move |b, _, window, _| {
                let (w, h) = (f32::from(b.size.width), f32::from(b.size.height));
                let place = |x: f32, y: f32| -> Point<Pixels> {
                    point(
                        b.origin.x + px(x * w),
                        b.origin.y + px(1. + (1. - y) * (h - 2.)),
                    )
                };
                match &shape {
                    Shape::Bars { edges, colors } => {
                        paint_bars(&xs, edges, colors, b, &place, window)
                    }
                    Shape::Curves { runs, look } => {
                        for (runs, color) in runs {
                            for run in runs {
                                paint_run(run, *color, *look, &place, window);
                            }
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
