use gpui::{
    App, FontWeight, IntoElement, RenderOnce, SharedString, Styled, Window, div, prelude::*, px,
};

use crate::theme::{ActiveTheme, GTextExt};
use crate::tokens::text;

#[derive(IntoElement)]
pub struct GGroupLabel {
    title: SharedString,
    side: f32,
    above: f32,
    below: f32,
    quiet: bool,
}

impl GGroupLabel {
    pub fn new(title: impl Into<SharedString>) -> Self {
        GGroupLabel {
            title: title.into(),
            side: 12.,
            above: 6.,
            below: 4.,
            quiet: false,
        }
    }

    pub fn inset(mut self, side: f32, above: f32, below: f32) -> Self {
        self.side = side;
        self.above = above;
        self.below = below;
        self
    }

    pub fn quiet(mut self) -> Self {
        self.quiet = true;
        self
    }
}

impl RenderOnce for GGroupLabel {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        div()
            .px(px(self.side))
            .pt(px(self.above))
            .pb(px(self.below))
            .g_text(text::CAPTION)
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(if self.quiet {
                colors.text_discret
            } else {
                colors.text_secondary
            })
            .child(self.title)
    }
}
