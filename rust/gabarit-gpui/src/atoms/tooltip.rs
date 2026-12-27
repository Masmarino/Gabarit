use gpui::{Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, div, px};

use crate::theme::{ActiveTheme, GTextExt};
use crate::tokens::{radius, text};

pub struct GTooltip {
    text: SharedString,
}

impl GTooltip {
    pub fn new(text: impl Into<SharedString>) -> Self {
        GTooltip { text: text.into() }
    }
}

impl Render for GTooltip {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.theme().colors;
        crate::glass::glass_on(
            div(),
            crate::glass::GMaterial::liquid(),
            px(radius::PILL),
            cx,
        )
        .relative()
        .px(px(10.))
        .py(px(4.))
        .g_text(text::CAPTION)
        .text_color(colors.ink)
        .child(div().relative().child(self.text.clone()))
    }
}
