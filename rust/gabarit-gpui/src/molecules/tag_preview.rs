use gpui::{
    App, FontWeight, Hsla, ImageSource, IntoElement, RenderOnce, SharedString, Window, div,
    prelude::*, px,
};

use crate::atoms::panel::framed;
use crate::corners::rounded_image;
use crate::theme::{GTextExt, alpha};
use crate::tokens::{radius, text};

#[derive(IntoElement)]
pub struct GTagPreview {
    letters: SharedString,
    color: Hsla,
    icon: Option<ImageSource>,
}

impl GTagPreview {
    pub fn new(letters: impl Into<SharedString>, color: impl Into<Hsla>) -> Self {
        GTagPreview {
            letters: letters.into(),
            color: color.into(),
            icon: None,
        }
    }

    pub fn icon(mut self, icon: Option<impl Into<ImageSource>>) -> Self {
        self.icon = icon.map(Into::into);
        self
    }
}

impl RenderOnce for GTagPreview {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let color = self.color;
        framed(px(radius::SM), alpha(color, 0.18), alpha(color, 0.5))
            .flex()
            .items_center()
            .gap(px(4.))
            .px(px(6.))
            .py(px(2.))
            .children(
                self.icon
                    .map(|icon| rounded_image(icon, radius::XS).size(px(14.))),
            )
            .child(
                div()
                    .g_text(text::CAPTION)
                    .font_weight(FontWeight::BOLD)
                    .text_color(color)
                    .child(self.letters),
            )
    }
}
