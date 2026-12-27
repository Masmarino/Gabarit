use gpui::{
    AnyElement, App, FontWeight, IntoElement, RenderOnce, SharedString, Window, black, div,
    prelude::*, px, white,
};

use crate::assets::icon;
use crate::relief::rim;
use crate::theme::{ActiveTheme, GTextExt, alpha};
use crate::tokens::text;

#[derive(IntoElement)]
pub struct GGifTile {
    width: f32,
    height: f32,
    radius: f32,
    picture: Option<AnyElement>,
    missing: Option<SharedString>,
}

impl GGifTile {
    pub fn new(width: f32, height: f32, radius: f32) -> Self {
        GGifTile {
            width,
            height,
            radius,
            picture: None,
            missing: None,
        }
    }

    pub fn picture(mut self, picture: impl IntoElement) -> Self {
        self.picture = Some(picture.into_any_element());
        self
    }

    pub fn missing(mut self, words: impl Into<SharedString>) -> Self {
        self.missing = Some(words.into());
        self
    }
}

impl RenderOnce for GGifTile {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let marked = self.missing.is_none();
        let waits = marked && self.picture.is_none();
        div()
            .relative()
            .w(px(self.width))
            .h(px(self.height))
            .rounded(px(self.radius))
            .overflow_hidden()
            .bg(alpha(colors.text_discret, 0.12))
            .when(self.picture.is_none(), |tile| {
                tile.flex().items_center().justify_center()
            })
            .children(self.picture)
            .children(self.missing.map(|words| {
                div()
                    .g_text(text::CAPTION)
                    .text_color(colors.text_discret)
                    .child(words)
            }))
            .when(waits, |tile| {
                tile.child(icon("image", px(26.), colors.text_discret))
            })
            .when(marked, |tile| {
                tile.child(
                    div()
                        .absolute()
                        .left(px(8.))
                        .bottom(px(8.))
                        .px(px(5.))
                        .rounded(px(4.))
                        .bg(black().opacity(0.45))
                        .g_text(text::CAPTION)
                        .font_weight(FontWeight::BOLD)
                        .text_color(white())
                        .child("GIF"),
                )
            })
            .child(rim(self.radius, colors.hairline))
    }
}
