use gpui::{
    App, Div, Hsla, ImageSource, Img, IntoElement, ObjectFit, ParentElement, Pixels, RenderOnce,
    SharedString, Styled, Window, div, prelude::*, px, rgb,
};

use crate::theme::GTextExt;
use crate::tokens::text;

const INK: u32 = 0x1d1d1f;

pub fn paper(ground: Option<Hsla>) -> Div {
    div()
        .w_full()
        .rounded(px(12.))
        .bg(ground.unwrap_or_else(|| rgb(0xffffff).into()))
        .text_color(rgb(INK))
        .when(ground.is_none(), |paper| paper.px(px(22.)))
        .py(px(18.))
        .overflow_hidden()
        .flex()
        .flex_col()
        .gap(px(10.))
}

pub fn rule(color: Option<Hsla>) -> Div {
    div()
        .h(px(1.))
        .w_full()
        .bg(color.unwrap_or_else(|| rgb(0xdcdce0).into()))
}

#[derive(Clone, Copy, Debug, Default)]
pub struct GBlockEdges {
    pub around: Option<Hsla>,
    pub over: Option<Hsla>,
    pub under: Option<Hsla>,
}

pub fn block(ground: Option<Hsla>, dark: bool, edges: GBlockEdges, radius: Option<f32>) -> Div {
    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(10.))
        .when_some(ground, |block, ground| {
            block
                .bg(ground)
                .text_color(rgb(if dark { 0xffffff } else { INK }))
        })
        .when_some(edges.over, |block, color| {
            block.border_t_1().border_color(color)
        })
        .when_some(edges.under, |block, color| {
            block.border_b_1().border_color(color)
        })
        .when_some(edges.around, |block, color| {
            block.border_1().border_color(color)
        })
        .when_some(radius, |block, radius| block.rounded(px(radius.min(24.))))
}

pub fn code<E: Styled>(paragraph: E) -> E {
    paragraph.bg(rgb(0xf4f4f6)).p(px(10.)).rounded(px(6.))
}

pub fn quoted<E: Styled>(paragraph: E) -> E {
    paragraph
        .border_l_2()
        .border_color(rgb(0xc8c8cc))
        .pl(px(12.))
        .text_color(rgb(0x55555a))
}

pub fn button(ground: Hsla) -> Div {
    div().px(px(18.)).py(px(8.)).rounded(px(8.)).bg(ground)
}

pub fn picture(source: impl Into<ImageSource>, radius: Option<f32>) -> Img {
    gpui::img(source)
        .max_w_full()
        .object_fit(ObjectFit::Contain)
        .when_some(radius, |picture, radius| picture.rounded(px(radius)))
}

#[derive(IntoElement)]
pub struct GPicturePlace {
    width: Pixels,
    height: Pixels,
    radius: f32,
    words: Option<SharedString>,
}

impl GPicturePlace {
    pub fn new(width: impl Into<Pixels>, height: impl Into<Pixels>) -> Self {
        GPicturePlace {
            width: width.into(),
            height: height.into(),
            radius: 6.,
            words: None,
        }
    }

    pub fn radius(mut self, radius: Option<f32>) -> Self {
        self.radius = radius.unwrap_or(6.);
        self
    }

    pub fn words(mut self, words: Option<impl Into<SharedString>>) -> Self {
        self.words = words.map(Into::into);
        self
    }
}

impl RenderOnce for GPicturePlace {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .w(self.width)
            .h(self.height)
            .max_w_full()
            .overflow_hidden()
            .rounded(px(self.radius))
            .bg(rgb(0xf1f1f4))
            .border_1()
            .border_color(rgb(0xe2e2e6))
            .flex()
            .items_center()
            .justify_center()
            .px(px(8.))
            .g_text(text::CAPTION)
            .text_color(rgb(0x8a8a90))
            .children(self.words)
    }
}
