use gpui::{App, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div, px};

use crate::atoms::typing_dots::GTypingDots;
use crate::theme::ActiveTheme;
use crate::zoom::scaled;

#[derive(IntoElement)]
pub struct GTypingBubble {
    name: SharedString,
    scale: f32,
}

impl GTypingBubble {
    pub fn new(name: impl Into<SharedString>) -> Self {
        GTypingBubble {
            name: name.into(),
            scale: 1.,
        }
    }

    pub fn scale(mut self, scale: f32) -> Self {
        self.scale = scale;
        self
    }
}

impl RenderOnce for GTypingBubble {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let k = scaled(self.scale);
        let (width, height): (f32, f32) = (12. + 29. + 12., 10. + 7. + 10.);
        let parts = [
            (0., 0., width, height, height / 2.),
            (-3., height - 8., 9., 9., 4.5),
            (-8., height - 3., 4., 4., 2.),
        ];
        let part = |grow: f32, (x, y, w, h, r): (f32, f32, f32, f32, f32)| {
            div()
                .absolute()
                .left(k(x) - px(grow))
                .top(k(y) - px(grow))
                .w(k(w) + px(2. * grow))
                .h(k(h) + px(2. * grow))
                .rounded(k(r) + px(grow))
        };
        div()
            .relative()
            .flex_none()
            .w(k(width))
            .h(k(height))
            .children(parts.map(|p| part(0., p).bg(colors.surface)))
            .children(parts.map(|p| part(0.5, p).border_1().border_color(colors.hairline)))
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(GTypingDots::new(self.name).in_bubble(self.scale)),
            )
    }
}
