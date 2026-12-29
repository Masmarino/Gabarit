use gpui::{
    App, Hsla, ImageSource, IntoElement, ObjectFit, ParentElement, RenderOnce, SharedString,
    Styled, Window, div, img, linear_color_stop, linear_gradient, prelude::*, px,
};

use crate::assets::icon;
use crate::relief;
use crate::theme::{ActiveTheme, GTextExt, black, white};
use crate::tokens::text;

#[derive(IntoElement)]
pub struct GMediaTile {
    width: f32,
    height: f32,
    radius: f32,
    shades: Option<(Hsla, Hsla)>,
    images: Vec<ImageSource>,
    empty: Option<&'static str>,
    play: bool,
    caption: Option<SharedString>,
    hidden: bool,
    hidden_label: Option<SharedString>,
}

impl GMediaTile {
    pub fn photo(width: f32, height: f32) -> Self {
        GMediaTile {
            width,
            height,
            radius: 14.,
            shades: None,
            images: Vec::new(),
            empty: Some("image"),
            play: false,
            caption: None,
            hidden: false,
            hidden_label: None,
        }
    }

    pub fn video(width: f32, height: f32, caption: impl Into<SharedString>) -> Self {
        GMediaTile {
            empty: None,
            play: true,
            caption: Some(caption.into()),
            ..Self::photo(width, height)
        }
    }

    pub fn sized(mut self, width: f32, height: f32) -> Self {
        self.width = width;
        self.height = height;
        self
    }

    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }

    pub fn shades(mut self, from: impl Into<Hsla>, to: impl Into<Hsla>) -> Self {
        self.shades = Some((from.into(), to.into()));
        self
    }

    /// Its place and its shades without its picture, until the person asks to see it; `label` in the middle.
    pub fn hidden(mut self, label: Option<SharedString>) -> Self {
        self.hidden = true;
        self.hidden_label = label;
        self
    }

    pub fn image(mut self, source: Option<impl Into<ImageSource>>) -> Self {
        self.images.extend(source.map(Into::into));
        self
    }
}

impl RenderOnce for GMediaTile {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let (from, to) = self.shades.unwrap_or((colors.track, colors.track));
        let nothing = self.images.is_empty() && !self.hidden;
        // GPUI clips a child to a rectangle only.
        let radius = px(self.radius);
        let shown = if self.hidden { Vec::new() } else { self.images };
        let images = shown.into_iter().map(move |source| {
            img(source)
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .rounded(radius)
                .object_fit(ObjectFit::Cover)
        });
        div()
            .relative()
            .w(px(self.width))
            .h(px(self.height))
            .rounded(px(self.radius))
            .bg(linear_gradient(
                170.,
                linear_color_stop(from, 0.),
                linear_color_stop(to, 1.),
            ))
            .flex()
            .items_center()
            .justify_center()
            .overflow_hidden()
            .children(images)
            .children(
                self.empty
                    .filter(|_| nothing)
                    .map(|name| icon(name, px(28.), white(0.7))),
            )
            .children(self.hidden_label.map(|label| {
                div()
                    .flex()
                    .items_center()
                    .gap(px(7.))
                    .px(px(12.))
                    .py(px(6.))
                    .rounded_full()
                    .bg(black(0.45))
                    .child(icon("eye-slash", px(16.), white(1.)))
                    .child(
                        div()
                            .g_text(text::CALLOUT)
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(white(1.))
                            .child(label),
                    )
            }))
            .when(self.play && !self.hidden, |tile| {
                tile.child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .size(px(46.))
                        .rounded_full()
                        .bg(black(0.45))
                        .border_1()
                        .border_color(white(0.4))
                        .child(icon("play-fill", px(20.), white(1.))),
                )
            })
            .children(self.caption.filter(|_| !self.hidden).map(|caption| {
                div()
                    .absolute()
                    .bottom(px(8.))
                    .left(px(10.))
                    .px(px(6.))
                    .py(px(1.))
                    .rounded(px(6.))
                    .bg(black(0.5))
                    .g_text(text::CAPTION)
                    .text_color(white(1.))
                    .child(caption)
            }))
            .when(!self.play, |tile| {
                tile.child(relief::rim(self.radius, colors.hairline))
            })
    }
}
