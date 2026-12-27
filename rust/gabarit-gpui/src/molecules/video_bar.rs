use gpui::{
    AnyElement, App, Div, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window,
    div, prelude::*, px, relative,
};

use crate::theme::{GTextExt, black, white};
use crate::tokens::text;

#[derive(IntoElement)]
pub struct GVideoBar {
    play: AnyElement,
    at: SharedString,
    length: SharedString,
    track: Option<AnyElement>,
}

impl GVideoBar {
    pub fn new(
        play: impl IntoElement,
        at: impl Into<SharedString>,
        length: impl Into<SharedString>,
    ) -> Self {
        GVideoBar {
            play: play.into_any_element(),
            at: at.into(),
            length: length.into(),
            track: None,
        }
    }

    pub fn track(mut self, track: impl IntoElement) -> Self {
        self.track = Some(track.into_any_element());
        self
    }
}

impl RenderOnce for GVideoBar {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let time = |words: SharedString| {
            div()
                .g_text(text::CAPTION)
                .text_color(white(0.75))
                .child(words)
        };
        div()
            .flex()
            .items_center()
            .gap(px(12.))
            .w_full()
            .max_w(px(720.))
            .px(px(14.))
            .py(px(8.))
            .rounded(px(18.))
            .bg(black(0.55))
            .child(self.play)
            .child(time(self.at))
            .children(self.track)
            .child(time(self.length))
    }
}

pub fn video_track(share: f32, moves: bool) -> Div {
    div()
        .relative()
        .flex_1()
        .h(px(22.))
        .flex()
        .items_center()
        .when(moves, |track| track.cursor_pointer())
        .child(
            div()
                .relative()
                .w_full()
                .h(px(5.))
                .rounded_full()
                .bg(white(0.22))
                .child(
                    div()
                        .absolute()
                        .left_0()
                        .top_0()
                        .h_full()
                        .w(relative(share))
                        .min_w(px(5.))
                        .rounded_full()
                        .bg(white(0.85)),
                ),
        )
}
