use gpui::{
    App, FontWeight, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div, px,
};

use crate::theme::{ActiveTheme, GTextExt};
use crate::tokens::text;

#[derive(gpui::IntoElement)]
pub struct GKeyCap {
    keys: SharedString,
}

impl GKeyCap {
    pub fn new(keys: impl Into<SharedString>) -> Self {
        GKeyCap { keys: keys.into() }
    }
}

impl RenderOnce for GKeyCap {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        div()
            .px(px(8.))
            .py(px(2.))
            .rounded(px(6.))
            .border_1()
            .border_color(colors.hairline)
            .bg(colors.background)
            .g_text(text::CAPTION)
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(colors.text_secondary)
            .child(self.keys)
    }
}
