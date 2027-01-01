use std::time::{Duration, Instant};

use gpui::{
    App, DispatchPhase, Entity, IntoElement, Pixels, PlatformInput, Point, RenderOnce, ScrollDelta,
    ScrollEvent, Styled, TouchPhase, Window, canvas, point, px,
};

use crate::motion;

/// How fast a notch is played: about two thirds of what is left every `PACE`.
const PACE: Duration = Duration::from_millis(50);
const END: f32 = 0.5;
/// A late frame does not play more than this at once.
const LONGEST_FRAME: Duration = Duration::from_millis(40);

/// What is left to scroll, played in whole pixels so that the text stays sharp.
#[derive(Default)]
struct Glide {
    left: Point<f32>,
    fraction: Point<f32>,
    at: Option<Instant>,
}

impl Glide {
    fn running(&self) -> bool {
        self.at.is_some()
    }

    fn stop(&mut self) {
        *self = Glide::default();
    }

    /// Notches add up; turning the wheel the other way leaves at once.
    fn push(&mut self, by: Point<f32>, now: Instant) {
        let add = |left: f32, by: f32| if left * by < 0. { by } else { left + by };
        self.left = point(add(self.left.x, by.x), add(self.left.y, by.y));
        self.at.get_or_insert(now);
    }

    fn step(&mut self, now: Instant) -> Point<f32> {
        let Some(at) = self.at else {
            return Point::default();
        };
        let elapsed = now.saturating_duration_since(at).min(LONGEST_FRAME);
        let share = 1. - (-elapsed.as_secs_f32() / PACE.as_secs_f32()).exp();
        let over = self.left.x.abs().max(self.left.y.abs()) * (1. - share) < END;
        let (x, rest_x) = whole(self.left.x, self.fraction.x, share, over);
        let (y, rest_y) = whole(self.left.y, self.fraction.y, share, over);
        if over {
            self.stop();
        } else {
            self.left = point(self.left.x * (1. - share), self.left.y * (1. - share));
            self.fraction = point(rest_x, rest_y);
            self.at = Some(now);
        }
        point(x, y)
    }
}

fn whole(left: f32, fraction: f32, share: f32, over: bool) -> (f32, f32) {
    let due = fraction + if over { left } else { left * share };
    let played = if over { due.round() } else { due.trunc() };
    (played, due - played)
}

/// A wheel that turns by notches, and not a trackpad or a fine wheel, which are smooth already.
fn notches(delta: ScrollDelta) -> Option<Point<f32>> {
    match delta {
        ScrollDelta::Lines(lines) if lines.y.abs() >= 1. && lines.y.abs() > lines.x.abs() => {
            Some(lines)
        }
        _ => None,
    }
}

/// Plays the notches of a mouse wheel as a short glide, in everything that scrolls in the window. It is the window's
/// first child: it hears the wheel before the rest.
#[derive(IntoElement)]
pub(crate) struct SmoothWheel;

impl RenderOnce for SmoothWheel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let glide = window.use_keyed_state("g-wheel", cx, |_, _| Glide::default());
        canvas(
            |_, _, _| {},
            move |_, _, window, _| {
                window.on_mouse_event(move |event: &ScrollEvent, phase, window, cx| {
                    if phase != DispatchPhase::Capture {
                        return;
                    }
                    let Some(lines) = notches(event.delta).filter(|_| !motion::reduced(cx)) else {
                        return;
                    };
                    cx.stop_propagation();
                    let line = window.line_height().as_f32();
                    let started = glide.update(cx, |glide, cx| {
                        let started = !glide.running();
                        glide.push(
                            point(lines.x * line, lines.y * line),
                            cx.background_executor().now(),
                        );
                        started
                    });
                    if started {
                        play(glide.clone(), event.clone(), TouchPhase::Started, window);
                    }
                });
            },
        )
        .absolute()
        .size_0()
    }
}

fn play(glide: Entity<Glide>, event: ScrollEvent, phase: TouchPhase, window: &Window) {
    window.on_next_frame(move |window, cx| {
        let now = cx.background_executor().now();
        let (by, running) = glide.update(cx, |glide, _| (glide.step(now), glide.running()));
        let moved = by != Point::default();
        let send = |by: Point<f32>, touch_phase, window: &mut Window, cx: &mut App| {
            let by: Point<Pixels> = point(px(by.x), px(by.y));
            window.dispatch_event(
                PlatformInput::Scroll(ScrollEvent {
                    position: window.mouse_position(),
                    delta: ScrollDelta::Pixels(by),
                    touch_phase,
                    ..event.clone()
                }),
                cx,
            );
        };
        if moved {
            send(by, phase, window, cx);
        }
        if running {
            let phase = if moved { TouchPhase::Moved } else { phase };
            play(glide, event, phase, window);
        } else {
            send(Point::default(), TouchPhase::Ended, window, cx);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: Duration = Duration::from_millis(16);

    fn played(glide: &mut Glide, mut now: Instant) -> Vec<f32> {
        let mut steps = Vec::new();
        while glide.running() {
            now += FRAME;
            steps.push(glide.step(now).y);
            assert!(steps.len() < 60, "the glide ends");
        }
        steps
    }

    #[test]
    fn a_notch_is_played_whole_in_a_few_frames() {
        let now = Instant::now();
        let mut glide = Glide::default();
        glide.push(point(0., -78.), now);
        let steps = played(&mut glide, now);
        assert_eq!(steps.iter().sum::<f32>(), -78.);
        assert!(steps.len() > 8 && steps.len() < 25, "{}", steps.len());
        assert!(steps.iter().all(|step| step.fract() == 0. && *step <= 0.));
        assert!(steps[0].abs() < 30., "no jump: {steps:?}");
    }

    #[test]
    fn notches_add_up_and_the_other_way_leaves_at_once() {
        let now = Instant::now();
        let mut glide = Glide::default();
        glide.push(point(0., -78.), now);
        glide.push(point(0., -78.), now);
        assert_eq!(glide.left.y, -156.);
        glide.push(point(0., 78.), now);
        assert_eq!(glide.left.y, 78.);
    }

    #[test]
    fn only_notches_are_smoothed() {
        assert!(notches(ScrollDelta::Lines(point(0., 3.))).is_some());
        assert!(notches(ScrollDelta::Lines(point(0., 0.2))).is_none());
        assert!(notches(ScrollDelta::Lines(point(3., 0.))).is_none());
        assert!(notches(ScrollDelta::Pixels(point(px(0.), px(40.)))).is_none());
    }
}
