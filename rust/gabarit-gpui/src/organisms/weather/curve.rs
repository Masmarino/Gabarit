use std::rc::Rc;

use gpui::{
    App, Bounds, ElementId, FontWeight, Hsla, InteractiveElement, IntoElement, MouseMoveEvent,
    ParentElement, PathBuilder, Pixels, RenderOnce, Role, SharedString, StatefulInteractiveElement,
    Styled, Window, canvas, div, point, px, relative, size,
};

use crate::assets::icon;
use crate::chart::GChartColor;
use crate::theme::{ActiveTheme, GTextExt, alpha};
use crate::tokens::{radius, text};

const DAY: f32 = 1440.;
const STROKE: f32 = 8.;
/// What the curve leaves above it for a value, and under it for the rain.
const ABOVE: f32 = 58.;
const BELOW: f32 = 52.;
const RAIN: f32 = 44.;
/// The hours a label needs on each side.
const ROOM: f32 = 2.5;

/// A day in one thick curve: its nights shaded, the rain under it, and now. The pointer reads any hour.
#[derive(IntoElement)]
pub struct GDayCurve {
    id: ElementId,
    label: SharedString,
    values: Rc<Vec<f32>>,
    low: f32,
    high: f32,
    color: Rc<dyn Fn(f32) -> Hsla>,
    behind: Vec<f32>,
    rain: Vec<f32>,
    sun: Option<Sun>,
    now: Option<f32>,
    write: Rc<dyn Fn(f32) -> String>,
    when: Rc<dyn Fn(usize) -> String>,
    height: f32,
}

#[derive(Clone)]
struct Sun {
    rise: (f32, SharedString),
    set: (f32, SharedString),
}

impl GDayCurve {
    /// One value an hour, from midnight, on a scale from `low` to `high`.
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        values: Vec<f32>,
        (low, high): (f32, f32),
        color: impl Fn(f32) -> Hsla + 'static,
    ) -> Self {
        GDayCurve {
            id: id.into(),
            label: label.into(),
            values: Rc::new(values),
            low,
            high,
            color: Rc::new(color),
            behind: Vec::new(),
            rain: Vec::new(),
            sun: None,
            now: None,
            write: Rc::new(|v| format!("{v:.0}")),
            when: Rc::new(|hour| format!("{hour} h")),
            height: 240.,
        }
    }

    /// A second measure on the same scale, thin, to compare.
    pub fn behind(mut self, values: Vec<f32>) -> Self {
        self.behind = values;
        self
    }

    /// The chance of rain of each hour, from 0 to 1.
    pub fn rain(mut self, chances: Vec<f32>) -> Self {
        self.rain = chances;
        self
    }

    /// Sunrise and sunset, in minutes since midnight and as written.
    pub fn sun(
        mut self,
        rise: (f32, impl Into<SharedString>),
        set: (f32, impl Into<SharedString>),
    ) -> Self {
        self.sun = Some(Sun {
            rise: (rise.0, rise.1.into()),
            set: (set.0, set.1.into()),
        });
        self
    }

    /// Now, in minutes since midnight.
    pub fn now(mut self, minute: f32) -> Self {
        self.now = Some(minute);
        self
    }

    pub fn write(mut self, value: impl Fn(f32) -> String + 'static) -> Self {
        self.write = Rc::new(value);
        self
    }

    pub fn when(mut self, hour: impl Fn(usize) -> String + 'static) -> Self {
        self.when = Rc::new(hour);
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }
}

/// The value at any moment, in hours: the curve goes through every hour and never beyond its neighbours.
fn at(values: &[f32], hour: f32) -> f32 {
    let last = values.len().saturating_sub(1);
    let start = (hour.max(0.).floor() as usize).min(last);
    let Some(&a) = values.get(start) else {
        return 0.;
    };
    // The last hour of the day goes on as the one before it.
    let going_on = |i: usize| match i.checked_sub(1) {
        Some(before) => values[i] - values[before],
        None => 0.,
    };
    let b = values
        .get(start + 1)
        .copied()
        .unwrap_or_else(|| a + going_on(start));
    let t = (hour - start as f32).clamp(0., 1.);
    let slope = |i: usize| -> f32 {
        if i == 0 {
            return values.get(1).map_or(0., |next| next - values[0]);
        }
        if i >= last {
            return going_on(last);
        }
        let (before, after) = (values[i] - values[i - 1], values[i + 1] - values[i]);
        if before * after <= 0. {
            0.
        } else {
            2. * before * after / (before + after)
        }
    };
    let (t2, t3) = (t * t, t * t * t);
    (2. * t3 - 3. * t2 + 1.) * a
        + (t3 - 2. * t2 + t) * slope(start)
        + (3. * t2 - 2. * t3) * b
        + (t3 - t2) * slope(start + 1)
}

/// Whether the curve turns down at this hour, and whether it turns up.
fn turns(values: &[f32], hour: usize) -> (bool, bool) {
    let (a, b, c) = (values[hour - 1], values[hour], values[hour + 1]);
    (b >= a && b >= c, b <= a && b <= c)
}

/// The hours whose value is written: the top and the bottom of the day, away from the edges, from now and from each other.
fn labelled(values: &[f32], now: Option<f32>) -> Vec<usize> {
    let far = |a: f32, b: f32| (a - b).abs() >= ROOM;
    let mut kept: Vec<usize> = Vec::new();
    let mut order: Vec<usize> = (1..values.len().saturating_sub(1)).collect();
    order.sort_by(|a, b| values[*b].total_cmp(&values[*a]));
    let picks = [order.first().copied(), order.last().copied()];
    for (hour, top) in picks
        .into_iter()
        .zip([true, false])
        .filter_map(|(h, top)| Some((h?, top)))
    {
        let turn = turns(values, hour);
        if !(if top { turn.0 } else { turn.1 }) {
            continue;
        }
        let free = now.is_none_or(|n| far(hour as f32, n / 60.))
            && kept.iter().all(|k| far(*k as f32, hour as f32));
        if free {
            kept.push(hour);
        }
    }
    kept
}

impl RenderOnce for GDayCurve {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let (id, height) = (self.id.clone(), self.height);
        let bounds = window.use_keyed_state((id.clone(), "bounds"), cx, |_, _| {
            Bounds::<Pixels>::default()
        });
        let pointer = window.use_keyed_state((id.clone(), "pointer"), cx, |_, _| None::<f32>);
        let rain_color = GChartColor::Blue.on(cx);
        let wet = self.rain.iter().any(|r| *r >= 0.05);
        let below = if wet { BELOW } else { 18. };
        let (low, high) = (self.low, self.high.max(self.low + 0.001));
        let top = move |value: f32| {
            ABOVE + (1. - ((value - low) / (high - low)).clamp(0., 1.)) * (height - ABOVE - below)
        };
        let read = pointer.read(cx).map(|x| {
            let last = self.values.len().saturating_sub(1);
            ((x * 24.).round().max(0.) as usize).min(last)
        });
        let mark = read.map(|h| h as f32).or(self.now.map(|m| m / 60.));

        let laid = bounds.clone();
        let (values, color) = (self.values.clone(), self.color.clone());
        let (behind, thin) = (self.behind.clone(), alpha(colors.text_primary, 0.35));
        let curve = canvas(
            move |b, _, cx| laid.update(cx, |kept, _| *kept = b),
            move |b, _, window, _| {
                let width = f32::from(b.size.width);
                let place = |values: &[f32], x: f32| {
                    point(
                        b.origin.x + px(x),
                        b.origin.y + px(top(at(values, x / width * 24.))),
                    )
                };
                if !behind.is_empty() {
                    let mut line = PathBuilder::stroke(px(2.));
                    line.move_to(place(&behind, 0.));
                    for x in (3..=width as usize).step_by(3) {
                        line.line_to(place(&behind, x as f32));
                    }
                    if let Ok(line) = line.build() {
                        window.paint_path(line, thin);
                    }
                }
                if values.is_empty() {
                    return;
                }
                // Round dots close enough to make one line, each in the colour of its value.
                let half = px(STROKE / 2.);
                let mut x = STROKE / 2.;
                while x <= width - STROKE / 2. {
                    let center = place(&values, x);
                    let dot = Bounds::new(center - point(half, half), size(px(STROKE), px(STROKE)));
                    window.paint_quad(
                        gpui::fill(dot, color(at(&values, x / width * 24.))).corner_radii(half),
                    );
                    let next = place(&values, x + 1.);
                    x += if f32::from(next.y - center.y).abs() > 1.5 {
                        0.5
                    } else {
                        1.
                    };
                }
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full();

        let night = |from: f32, to: f32| {
            div()
                .absolute()
                .top_0()
                .h_full()
                .left(relative(from / DAY))
                .w(relative((to - from) / DAY))
                .rounded(px(radius::MD))
                .bg(alpha(colors.text_primary, 0.05))
        };
        let nights = self.sun.clone().into_iter().flat_map(|sun| {
            let moment = |(_, written): (f32, SharedString)| {
                div()
                    .absolute()
                    .top(px(8.))
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .whitespace_nowrap()
                    .g_text(text::CAPTION)
                    .text_color(colors.text_secondary)
                    .child(icon("sun-horizon", px(15.), GChartColor::Yellow.on(cx)))
                    .child(written)
            };
            [
                night(0., sun.rise.0).child(moment(sun.rise).right(px(10.))),
                night(sun.set.0, DAY).child(moment(sun.set).left(px(10.))),
            ]
        });
        let bars = self
            .rain
            .iter()
            .enumerate()
            .filter(|(_, r)| **r >= 0.05)
            .map(|(hour, chance)| {
                div()
                    .absolute()
                    .bottom_0()
                    .left(relative((hour as f32 + 0.18) / 24.))
                    .w(relative(0.64 / 24.))
                    .h(px((chance.min(1.) * RAIN).max(3.)))
                    .rounded_t(px(4.))
                    .bg(alpha(rain_color, 0.55))
            });
        let shower = (0..self.rain.len())
            .max_by(|a, b| self.rain[*a].total_cmp(&self.rain[*b]))
            .filter(|hour| self.rain[*hour] >= 0.2)
            .map(|hour| {
                div()
                    .absolute()
                    .bottom(px(self.rain[hour] * RAIN + 3.))
                    .left(relative((hour as f32 + 0.5) / 24.))
                    .w_0()
                    .flex()
                    .justify_center()
                    .whitespace_nowrap()
                    .g_text(text::CAPTION)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rain_color)
                    .child(format!("{:.0} %", self.rain[hour] * 100.))
            });
        let written = |hour: f32, content: String, color: Hsla, under: bool| {
            div()
                .absolute()
                .left(relative((hour / 24.).clamp(0.03, 0.97)))
                .top(px(
                    top(at(&self.values, hour)) + if under { 10. } else { -34. }
                ))
                .w_0()
                .flex()
                .justify_center()
                .whitespace_nowrap()
                .g_text(text::HEADLINE)
                .text_color(color)
                .child(content)
        };
        let labels: Vec<_> = if read.is_some() {
            Vec::new()
        } else {
            labelled(&self.values, self.now)
                .into_iter()
                .filter_map(|h| {
                    let under = !turns(&self.values, h).0;
                    let near = (h - 1..=h + 1)
                        .filter_map(|h| self.rain.get(h))
                        .fold(0f32, |a, b| a.max(*b));
                    let shower = near * RAIN + if near >= 0.2 { 18. } else { 0. };
                    // In the hollow of the curve, the value is written under it or not at all.
                    if under && top(self.values[h]) + 34. > height - shower {
                        return None;
                    }
                    let content = (self.write)(self.values[h]);
                    Some(written(h as f32, content, colors.text_primary, under))
                })
                .collect()
        };
        let marker = mark.filter(|_| !self.values.is_empty()).map(|hour| {
            let content = match read {
                Some(h) => format!("{}, {}", (self.when)(h), (self.write)(self.values[h])),
                None => (self.write)(at(&self.values, hour)),
            };
            let ink = if read.is_some() {
                colors.text_primary
            } else {
                colors.accent
            };
            let hour_part = relative((hour / 24.).clamp(0.008, 0.992));
            let written_ink = if read.is_some() {
                colors.text_primary
            } else {
                colors.accent_text
            };
            [
                written(hour, content, written_ink, false),
                div()
                    .absolute()
                    .left(hour_part)
                    .top(px(top(at(&self.values, hour)) - 10.))
                    .ml(px(-10.))
                    .size(px(20.))
                    .rounded_full()
                    .bg(colors.background)
                    .border_4()
                    .border_color(ink),
            ]
        });

        let left = pointer.clone();
        let plot = div()
            .id(id)
            .role(Role::Image)
            .aria_label(self.label.clone())
            .relative()
            .w_full()
            .h(px(height))
            .children(nights)
            .children(bars)
            .child(curve)
            .children(shower)
            .children(labels)
            .children(marker.into_iter().flatten())
            .on_mouse_move(move |event: &MouseMoveEvent, _, cx| {
                let b = *bounds.read(cx);
                let x = f32::from(event.position.x - b.origin.x) / f32::from(b.size.width).max(1.);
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
        let times = div()
            .flex()
            .g_text(text::CAPTION)
            .text_color(colors.text_secondary)
            .children(
                [0, 6, 12, 18].map(|h| div().w(relative(0.25)).flex_none().child((self.when)(h))),
            );
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(plot)
            .child(times)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_curve_goes_through_its_hours_and_stays_between_them() {
        let values = [4., 9., 7., 7., 2.];
        for (hour, value) in values.iter().enumerate() {
            assert_eq!(at(&values, hour as f32), *value);
        }
        assert!((0..=40).all(|i| (1.99..=9.01).contains(&at(&values, i as f32 / 10.))));
        assert_eq!((at(&[7.], 3.), at(&[], 3.), at(&values, -1.)), (7., 0., 4.));
        assert_eq!(at(&values, 2.5), 7.);
        assert_eq!(at(&[1., 2., 3.], 3.), 4., "the day ends as it was going");
    }

    #[test]
    fn a_label_never_covers_another() {
        let day: Vec<f32> = (0..24).map(|h| -((h as f32 - 15.).powi(2))).collect();
        assert_eq!(labelled(&day, None), [15]);
        assert_eq!(labelled(&day, Some(14. * 60.)), Vec::<usize>::new());
        assert_eq!(labelled(&[5., 3., 4., 6., 9., 7.], None), [4, 1]);
        assert_eq!(labelled(&[1., 1.], None), Vec::<usize>::new());
    }
}
