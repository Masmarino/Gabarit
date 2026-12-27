use gpui::{
    App, Hsla, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div,
    prelude::*, px,
};

use crate::assets::icon;
use crate::theme::{ActiveTheme, GTextExt, alpha};
use crate::tokens::text;

enum Mark {
    Icon(SharedString),
    Text(SharedString),
}

#[derive(IntoElement)]
pub struct GIconTile {
    mark: Mark,
    size: f32,
    mark_size: Option<f32>,
    radius: Option<f32>,
    tint: Option<Hsla>,
    ground: Option<Hsla>,
    opacity: f32,
}

impl GIconTile {
    pub fn new(icon: impl Into<SharedString>) -> Self {
        GIconTile {
            mark: Mark::Icon(icon.into()),
            size: 32.,
            mark_size: None,
            radius: None,
            tint: None,
            ground: None,
            opacity: 0.12,
        }
    }

    pub fn text(text: impl Into<SharedString>) -> Self {
        GIconTile {
            mark: Mark::Text(text.into()),
            ..GIconTile::new("")
        }
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    pub fn icon_size(mut self, size: f32) -> Self {
        self.mark_size = Some(size);
        self
    }

    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(radius);
        self
    }

    pub fn tint(mut self, tint: impl Into<Hsla>) -> Self {
        self.tint = Some(tint.into());
        self
    }

    pub fn wash(mut self, opacity: f32) -> Self {
        self.opacity = opacity;
        self
    }

    pub fn ground(mut self, ground: impl Into<Hsla>) -> Self {
        self.ground = Some(ground.into());
        self
    }
}

impl RenderOnce for GIconTile {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let tint = self.tint.unwrap_or(colors.accent);
        let mark = match self.mark {
            Mark::Icon(name) => {
                icon(&name, px(self.mark_size.unwrap_or(self.size / 2.)), tint).into_any_element()
            }
            Mark::Text(label) => div()
                .g_text(text::HEADLINE)
                .text_color(tint)
                .child(label)
                .into_any_element(),
        };
        div()
            .size(px(self.size))
            .flex_none()
            .map(|tile| match self.radius {
                Some(radius) => tile.rounded(px(radius)),
                None => tile.rounded_full(),
            })
            .bg(self.ground.unwrap_or(alpha(tint, self.opacity)))
            .flex()
            .items_center()
            .justify_center()
            .child(mark)
    }
}
