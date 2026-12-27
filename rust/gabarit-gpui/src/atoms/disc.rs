use gpui::{
    AnyElement, App, Hsla, IntoElement, ParentElement, RenderOnce, StyleRefinement, Styled, Window,
    div, linear_color_stop, linear_gradient, prelude::*, px,
};

use crate::assets::icon;
use crate::relief::halo;

#[derive(IntoElement)]
pub struct GDisc {
    size: f32,
    color: Option<Hsla>,
    gradient: Option<(f32, Hsla, Hsla)>,
    rim: Option<Hsla>,
    halo: Option<(Hsla, f32)>,
    icon: Option<(&'static str, f32, Hsla)>,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl GDisc {
    pub fn new(size: f32) -> Self {
        GDisc {
            size,
            color: None,
            gradient: None,
            rim: None,
            halo: None,
            icon: None,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }

    pub fn gradient(mut self, angle: f32, from: impl Into<Hsla>, to: impl Into<Hsla>) -> Self {
        self.gradient = Some((angle, from.into(), to.into()));
        self
    }

    pub fn rim(mut self, color: impl Into<Hsla>) -> Self {
        self.rim = Some(color.into());
        self
    }

    pub fn halo(mut self, color: impl Into<Hsla>, radius: f32) -> Self {
        self.halo = Some((color.into(), radius));
        self
    }

    pub fn icon(mut self, name: &'static str, size: f32, ink: impl Into<Hsla>) -> Self {
        self.icon = Some((name, size, ink.into()));
        self
    }
}

impl ParentElement for GDisc {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for GDisc {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for GDisc {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let mut disc = div()
            .flex_none()
            .size(px(self.size))
            .rounded_full()
            .flex()
            .items_center()
            .justify_center()
            .when_some(self.color, |disc, color| disc.bg(color))
            .when_some(self.gradient, |disc, (angle, from, to)| {
                disc.bg(linear_gradient(
                    angle,
                    linear_color_stop(from, 0.),
                    linear_color_stop(to, 1.),
                ))
            })
            .when_some(self.rim, |disc, rim| disc.border_1().border_color(rim))
            .when_some(self.halo, |disc, (color, radius)| {
                disc.shadow(vec![halo(color, radius)])
            });
        disc.style().refine(&self.style);
        disc.children(self.icon.map(|(name, size, ink)| icon(name, px(size), ink)))
            .children(self.children)
    }
}
