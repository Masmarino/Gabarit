//! A mouse wheel turns by notches: the window plays them as a glide, in everything that scrolls.

use std::time::Duration;

use gabarit_gpui::window::window_frame;
use gpui::{
    Context, IntoElement, ListAlignment, ListState, PlatformInput, Render, ScrollDelta,
    ScrollEvent, TestAppContext, TouchPhase, Window, WindowHandle, div, list, point, prelude::*,
    px,
};

struct Page(ListState);

impl Render for Page {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let rows = list(self.0.clone(), |_, _, _| div().h(px(50.)).into_any()).size_full();
        window_frame(rows, window, cx)
    }
}

fn open(cx: &mut TestAppContext) -> (ListState, WindowHandle<Page>) {
    cx.update(gabarit_gpui::theme::init);
    let state = ListState::new(100, ListAlignment::Top, px(200.)).measure_all();
    let page = state.clone();
    let window = cx.add_window(|_, _| Page(page));
    draw(window, cx);
    (state, window)
}

fn draw(window: WindowHandle<Page>, cx: &mut TestAppContext) {
    cx.update_window(window.into(), |_, window, cx| window.draw(cx).clear(cx))
        .unwrap();
}

fn turn(delta: ScrollDelta, window: WindowHandle<Page>, cx: &mut TestAppContext) {
    let position = point(px(20.), px(20.));
    cx.update_window(window.into(), |_, window, cx| {
        window.dispatch_event(
            PlatformInput::MouseMove(gpui::MouseMoveEvent {
                position,
                ..Default::default()
            }),
            cx,
        );
        window.dispatch_event(
            PlatformInput::Scroll(ScrollEvent {
                position,
                delta,
                touch_phase: TouchPhase::Moved,
                ..Default::default()
            }),
            cx,
        );
    })
    .unwrap();
}

fn scrolled(state: &ListState) -> f32 {
    -state.scroll_px_offset_for_scrollbar().y.as_f32()
}

#[gpui::test]
fn a_notch_glides_to_its_place(cx: &mut TestAppContext) {
    let (state, window) = open(cx);
    turn(ScrollDelta::Lines(point(0., -3.)), window, cx);
    assert_eq!(scrolled(&state), 0., "nothing jumps with the notch itself");
    let mut places = vec![0.];
    for _ in 0..40 {
        cx.executor().advance_clock(Duration::from_millis(16));
        let played = cx
            .update_window(window.into(), |_, window, cx| {
                window.simulate_next_frame(cx)
            })
            .unwrap();
        draw(window, cx);
        if played == 0 {
            break;
        }
        places.push(scrolled(&state));
    }
    let end = *places.last().unwrap();
    assert!(end > 50. && end < 100., "three lines: {end}");
    assert!(places.len() > 8 && places.len() < 30, "{}", places.len());
    let steps: Vec<f32> = places.windows(2).map(|two| two[1] - two[0]).collect();
    assert!(
        steps.iter().all(|step| (0. ..end / 2.).contains(step)),
        "always onwards, never half the way at once: {steps:?}"
    );
}

#[gpui::test]
fn a_trackpad_is_followed_at_once(cx: &mut TestAppContext) {
    let (state, window) = open(cx);
    turn(ScrollDelta::Pixels(point(px(0.), px(-30.))), window, cx);
    assert_eq!(scrolled(&state), 30.);
}
