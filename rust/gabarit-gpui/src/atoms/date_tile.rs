use gpui::{
    App, FontWeight, Hsla, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window,
    div, px,
};

use crate::theme::{ActiveTheme, GTextExt, alpha};
use crate::tokens::text;

#[derive(IntoElement)]
pub struct GDateTile {
    day: SharedString,
    number: SharedString,
    tint: Option<Hsla>,
}

impl GDateTile {
    pub fn new(day: impl Into<SharedString>, number: impl Into<SharedString>) -> Self {
        GDateTile {
            day: day.into(),
            number: number.into(),
            tint: None,
        }
    }

    pub fn tint(mut self, tint: impl Into<Hsla>) -> Self {
        self.tint = Some(tint.into());
        self
    }
}

impl RenderOnce for GDateTile {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let tint = self.tint.unwrap_or(colors.accent);
        div()
            .w(px(44.))
            .flex_none()
            .flex()
            .flex_col()
            .items_center()
            .py(px(4.))
            .rounded(px(10.))
            .bg(alpha(tint, 0.14))
            .child(
                div()
                    .g_text(text::CAPTION_2)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(tint)
                    .child(self.day),
            )
            .child(
                div()
                    .g_text(text::TITLE_3)
                    .text_color(colors.text_primary)
                    .child(self.number),
            )
    }
}
