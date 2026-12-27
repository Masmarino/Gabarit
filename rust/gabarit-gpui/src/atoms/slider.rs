use std::rc::Rc;

use gpui::{
    AccessibleAction, App, Bounds, CursorStyle, ElementId, Empty, IntoElement, KeyDownEvent,
    ParentElement, Pixels, RenderOnce, Role, SharedString, Styled, Window, canvas, div, prelude::*,
    px, relative,
};

use crate::atoms::switch::{ChangeHandler, glass_knob};
use crate::button::metrics;
use crate::motion;
use crate::relief::{GPointer, Live};
use crate::theme::{ActiveTheme, alpha, black};
use crate::tokens::opacity;

struct SliderDrag;

#[derive(IntoElement)]
pub struct GSlider {
    id: ElementId,
    value: f64,
    min: f64,
    max: f64,
    step: Option<f64>,
    label: SharedString,
    format: Option<Rc<dyn Fn(f64) -> String>>,
    disabled: bool,
    preview: Option<GPointer>,
    on_change: Option<ChangeHandler<f64>>,
}

impl GSlider {
    pub fn new(id: impl Into<ElementId>, value: f64, min: f64, max: f64) -> Self {
        GSlider {
            id: id.into(),
            value,
            min,
            max,
            step: None,
            label: SharedString::default(),
            format: None,
            disabled: false,
            preview: None,
            on_change: None,
        }
    }

    pub fn step(mut self, step: f64) -> Self {
        self.step = Some(step);
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    pub fn format(mut self, format: impl Fn(f64) -> String + 'static) -> Self {
        self.format = Some(Rc::new(format));
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn preview(mut self, preview: Option<GPointer>) -> Self {
        self.preview = preview;
        self
    }

    pub fn on_change(mut self, handler: impl Fn(&f64, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |value, window, cx| {
            handler(&value, window, cx)
        }));
        self
    }
}

fn slider_value(fraction: f64, min: f64, max: f64, step: Option<f64>) -> f64 {
    let mut value = min + fraction.clamp(0., 1.) * (max - min);
    if let Some(step) = step.filter(|step| *step > 0.) {
        value = min + ((value - min) / step).round() * step;
    }
    value.clamp(min, max)
}

impl RenderOnce for GSlider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // GPUI's mouse events do not carry the element's bounds.
        let track_bounds =
            window.use_keyed_state(self.id.clone(), cx, |_, _| Bounds::<Pixels>::default());
        let colors = cx.theme().colors;
        let reduce_motion = cx.theme().reduce_motion;
        let live = Live::new("g-slider", self.preview, !self.disabled);
        let (min, max, step, value) = (self.min, self.max, self.step, self.value);
        let fraction = if max > min {
            ((value - min) / (max - min)).clamp(0., 1.)
        } else {
            0.
        } as f32;
        let knob_size = 16.0;
        let (held_state, press) = motion::use_press(self.id.clone(), window, cx);
        let held = live.pressed() || (live.follows() && held_state);
        let lit = live.hovered();
        let knob_rim = if held {
            alpha(colors.border, 0.0)
        } else if lit {
            colors.border
        } else {
            alpha(colors.border, 0.5)
        };
        let knob_shadow = |held: bool, lit: bool| {
            let (color, blur, y) = if held {
                (alpha(colors.accent, 0.3), 4., 0.)
            } else if lit {
                (black(0.22), 2.5, 1.)
            } else {
                (black(0.15), 1.5, 1.)
            };
            vec![gpui::BoxShadow::new(px(0.), px(y), color).blur_radius(px(blur))]
        };
        let scale = |held: bool, lit: bool| {
            if reduce_motion {
                1.
            } else if held {
                1.1
            } else if lit {
                1.06
            } else {
                1.
            }
        };
        let knob_px = |held, lit| px(knob_size * scale(held, lit));
        let group = SharedString::new_static(live.group);
        let mut thumb = glass_knob(knob_px(held, lit), held, cx)
            .id("g-slider-knob")
            .absolute()
            .top(relative(0.5))
            .size(knob_px(held, lit))
            .border_1()
            .border_color(knob_rim)
            .shadow(knob_shadow(held, lit));
        if live.follows() && !held {
            let (hover_rim, hover_shadow, hover_size) = (
                colors.border,
                knob_shadow(false, true),
                knob_px(false, true),
            );
            thumb = thumb.group_hover(group, move |style| {
                style
                    .border_color(hover_rim)
                    .shadow(hover_shadow)
                    .size(hover_size)
            });
        }
        let thumb = thumb
            .left(gpui::DefiniteLength::Fraction(fraction))
            .ml(px(-knob_size / 2.))
            .mt(px(-knob_size / 2.));

        let format = self.format.clone();
        let spoken = format.map_or_else(
            || format!("{:.0} %", fraction * 100.),
            |format| format(value),
        );
        let nudge_step = step.unwrap_or((max - min) / 20.);
        let on_change = self.on_change.clone();
        let mut slider = div()
            .id(self.id.clone())
            .group("g-slider")
            .relative()
            .flex()
            .items_center()
            .h(px(metrics::COMPACT - 8.))
            .min_w(px(120.))
            .w_full()
            .px(px(knob_size / 2.))
            .role(Role::Slider)
            .aria_label(self.label.clone())
            .aria_numeric_value(value)
            .aria_min_numeric_value(min)
            .aria_max_numeric_value(max)
            .aria_numeric_value_step(nudge_step)
            .aria_value(SharedString::from(spoken))
            .when(self.disabled, |this| this.opacity(opacity::DISABLED));
        if live.follows() {
            slider = motion::on_press(slider, &press)
                .cursor(CursorStyle::PointingHand)
                .focusable()
                .tab_stop(true);
            if let Some(handler) = on_change {
                let nudge = {
                    let handler = handler.clone();
                    move |steps: f64, window: &mut Window, cx: &mut App| {
                        handler((value + steps * nudge_step).clamp(min, max), window, cx)
                    }
                };
                let nudge = Rc::new(nudge);
                let (up, down, keys) = (nudge.clone(), nudge.clone(), nudge.clone());
                let (press, drag) = (handler.clone(), handler.clone());
                let inset = knob_size / 2.;
                slider = slider
                    .on_a11y_action(AccessibleAction::Increment, move |_, window, cx| {
                        up(1., window, cx)
                    })
                    .on_a11y_action(AccessibleAction::Decrement, move |_, window, cx| {
                        down(-1., window, cx)
                    })
                    .on_key_down(move |event: &KeyDownEvent, window, cx| {
                        match event.keystroke.key.as_str() {
                            "left" | "down" => keys(-1., window, cx),
                            "right" | "up" => keys(1., window, cx),
                            _ => {}
                        }
                    })
                    .on_mouse_down(gpui::MouseButton::Left, {
                        let track_bounds = track_bounds.clone();
                        move |event, window, cx| {
                            let bounds = *track_bounds.read(cx);
                            let width = bounds.size.width.max(px(1.));
                            let x = event.position.x - bounds.left();
                            press(slider_value((x / width) as f64, min, max, step), window, cx);
                        }
                    })
                    .on_drag(SliderDrag, |_, _, _, cx| cx.new(|_| Empty))
                    .on_drag_move::<SliderDrag>(move |event, window, cx| {
                        let bounds = event.bounds;
                        let width = (bounds.size.width - px(2. * inset)).max(px(1.));
                        let x = event.event.position.x - bounds.left() - px(inset);
                        drag(slider_value((x / width) as f64, min, max, step), window, cx);
                    });
            }
        }
        slider.child(
            div()
                .relative()
                .w_full()
                .child({
                    let track_bounds = track_bounds.clone();
                    canvas(
                        move |bounds, _, cx| track_bounds.update(cx, |stored, _| *stored = bounds),
                        |_, _, _, _| {},
                    )
                    .absolute()
                    .size_full()
                })
                .h(px(4.))
                .rounded_full()
                .bg(colors.track)
                .child(
                    div()
                        .absolute()
                        .top_0()
                        .left(px(-knob_size / 2.))
                        .h_full()
                        .w(relative(fraction))
                        .ml(px(0.))
                        .pl(px(knob_size / 2.))
                        .rounded_full()
                        .bg(colors.accent)
                        .child(Empty),
                )
                .child(thumb),
        )
    }
}
