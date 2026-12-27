use gpui::{App, IntoElement, RenderOnce, Styled, Window, div, prelude::*, px};

use crate::theme::ActiveTheme;

#[derive(IntoElement)]
pub struct GDropLine {
    above: bool,
}

impl GDropLine {
    pub fn above() -> Self {
        GDropLine { above: true }
    }

    pub fn below() -> Self {
        GDropLine { above: false }
    }
}

impl RenderOnce for GDropLine {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let accent = cx.theme().colors.accent;
        div()
            .absolute()
            .left(px(10.))
            .right(px(10.))
            .h(px(7.))
            .map(|line| {
                if self.above {
                    line.top(px(-4.))
                } else {
                    line.bottom(px(-4.))
                }
            })
            .flex()
            .items_center()
            .child(
                div()
                    .flex_none()
                    .size(px(7.))
                    .rounded_full()
                    .border_2()
                    .border_color(accent),
            )
            .child(div().flex_1().h(px(2.)).bg(accent))
    }
}
