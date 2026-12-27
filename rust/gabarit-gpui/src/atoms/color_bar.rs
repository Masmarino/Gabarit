use gpui::{
    App, Hsla, IntoElement, RenderOnce, StyleRefinement, Styled, Window, div, prelude::*, px,
};

use crate::corners::GCorners;
use crate::relief::halo;

#[derive(IntoElement)]
pub struct GColorBar {
    color: Hsla,
    halo: Option<(Hsla, f32)>,
    edge: Option<f32>,
    standing: bool,
    style: StyleRefinement,
}

impl GColorBar {
    pub fn new(color: impl Into<Hsla>) -> Self {
        GColorBar {
            color: color.into(),
            halo: None,
            edge: None,
            standing: false,
            style: StyleRefinement::default(),
        }
    }

    pub fn halo(mut self, color: impl Into<Hsla>, radius: f32) -> Self {
        self.halo = Some((color.into(), radius));
        self
    }

    pub fn edge(mut self, inset: f32) -> Self {
        self.edge = Some(inset);
        self
    }

    pub fn standing(color: impl Into<Hsla>, height: f32) -> Self {
        let mut bar = GColorBar::new(color);
        bar.standing = true;
        bar.style.size.height = Some(px(height).into());
        bar
    }
}

impl Styled for GColorBar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for GColorBar {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let mut bar = div()
            .flex_none()
            .bg(self.color)
            .map(|bar| match self.edge {
                Some(inset) => bar
                    .absolute()
                    .left_0()
                    .top(px(inset))
                    .bottom(px(inset))
                    .w(px(4.))
                    .rounded_r(px(2.)),
                None if self.standing => bar.w_full().corners(crate::corners::top(3.)),
                None => bar.w(px(4.)).rounded_full(),
            })
            .when_some(self.halo, |bar, (color, radius)| {
                bar.shadow(vec![halo(color, radius)])
            });
        bar.style().refine(&self.style);
        bar
    }
}
