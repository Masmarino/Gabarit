//! A volume on a dark ground (5.2): a call, a player. White whatever the theme.

use std::rc::Rc;

use crate::theme::white;
use gpui::{
    AccessibleAction, App, AppContext, Bounds, CursorStyle, Empty, InteractiveElement, IntoElement,
    KeyDownEvent, MouseButton, MouseDownEvent, ParentElement, Pixels, RenderOnce, Role,
    SharedString, StatefulInteractiveElement, Styled, Window, canvas, div, prelude::*, px,
};

use crate::assets::icon;
use crate::keyboard::{GReachable as _, focus_ring_on_dark};

/// A step of the keyboard and of a screen reader.
const STEP: f32 = 0.05;

/// The drag, followed even when the pointer leaves the track.
struct Dragged;

/// The share of the track under `x`, from 0 to 1.
fn share(x: Pixels, bounds: Bounds<Pixels>) -> f32 {
    (f32::from(x - bounds.origin.x) / f32::from(bounds.size.width).max(1.)).clamp(0., 1.)
}

#[derive(IntoElement)]
pub struct GVolumeSlider {
    id: &'static str,
    label: SharedString,
    level: f32,
    set: Rc<dyn Fn(f32, &mut App)>,
}

impl GVolumeSlider {
    /// `label`: what it sets, for a screen reader. `level` from 0 to 1.
    pub fn new(
        id: &'static str,
        label: impl Into<SharedString>,
        level: f32,
        set: impl Fn(f32, &mut App) + 'static,
    ) -> Self {
        GVolumeSlider {
            id,
            label: label.into(),
            level: level.clamp(0., 1.),
            set: Rc::new(set),
        }
    }
}

impl RenderOnce for GVolumeSlider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let bounds = window.use_keyed_state(self.id, cx, |_, _| Bounds::<Pixels>::default());
        let level = self.level;
        let step = {
            let set = self.set.clone();
            Rc::new(move |way: f32, cx: &mut App| set((level + way * STEP).clamp(0., 1.), cx))
        };
        let (more, less, keys) = (step.clone(), step.clone(), step);
        let (press, drag) = (self.set.clone(), self.set);
        div()
            .flex()
            .items_center()
            .gap(px(8.))
            .w_full()
            .child(icon(
                if level <= 0. {
                    "speaker-slash"
                } else {
                    "speaker-high"
                },
                px(13.),
                white(0.6),
            ))
            .child(
                div()
                    .id(self.id)
                    .role(Role::Slider)
                    .aria_label(self.label)
                    .aria_numeric_value(f64::from(level))
                    .aria_min_numeric_value(0.)
                    .aria_max_numeric_value(1.)
                    .aria_numeric_value_step(f64::from(STEP))
                    .aria_value(SharedString::from(format!("{:.0} %", level * 100.)))
                    .reachable_with(focus_ring_on_dark())
                    .relative()
                    .flex_1()
                    .min_w_0()
                    .h(px(22.))
                    .flex()
                    .items_center()
                    .rounded(px(6.))
                    .cursor(CursorStyle::PointingHand)
                    .on_a11y_action(AccessibleAction::Increment, move |_, _, cx| more(1., cx))
                    .on_a11y_action(AccessibleAction::Decrement, move |_, _, cx| less(-1., cx))
                    .on_key_down(move |event: &KeyDownEvent, _, cx| {
                        match event.keystroke.key.as_str() {
                            "left" | "down" => {
                                cx.stop_propagation();
                                keys(-1., cx);
                            }
                            "right" | "up" => {
                                cx.stop_propagation();
                                keys(1., cx);
                            }
                            _ => {}
                        }
                    })
                    .on_mouse_down(MouseButton::Left, {
                        let bounds = bounds.clone();
                        move |event: &MouseDownEvent, _, cx| {
                            let at = share(event.position.x, *bounds.read(cx));
                            press(at, cx);
                        }
                    })
                    .on_drag(Dragged, |_, _, _, cx| cx.new(|_| Empty))
                    .on_drag_move::<Dragged>(move |event, _, cx| {
                        drag(share(event.event.position.x, event.bounds), cx)
                    })
                    .child(
                        canvas(
                            move |b, _, cx| bounds.update(cx, |kept, _| *kept = b),
                            |_, _, _, _| {},
                        )
                        .absolute()
                        .size_full(),
                    )
                    .child(
                        div()
                            .relative()
                            .w_full()
                            .h(px(7.))
                            .rounded_full()
                            .bg(white(0.22))
                            .child(
                                div()
                                    .absolute()
                                    .left_0()
                                    .top_0()
                                    .h_full()
                                    .w(gpui::relative(level))
                                    .when(level > 0., |this| this.min_w(px(7.)))
                                    .rounded_full()
                                    .bg(white(0.72)),
                            ),
                    ),
            )
            .child(icon("speaker-high-fill", px(13.), white(0.6)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_share_follows_the_pointer_within_the_track() {
        let bounds = Bounds::new(gpui::point(px(100.), px(0.)), gpui::size(px(200.), px(22.)));
        assert_eq!(share(px(150.), bounds), 0.25);
        assert_eq!(share(px(20.), bounds), 0.);
        assert_eq!(share(px(900.), bounds), 1.);
        assert_eq!(share(px(900.), Bounds::default()), 1.);
    }
}
