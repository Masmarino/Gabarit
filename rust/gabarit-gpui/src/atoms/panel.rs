use gpui::{
    AnyElement, App, Div, Hsla, IntoElement, ParentElement, Pixels, RenderOnce, StyleRefinement,
    Styled, Window, div, linear_color_stop, linear_gradient, prelude::*, px,
};

pub fn flat(radius: f32, color: impl Into<Hsla>) -> Div {
    div().rounded(px(radius)).bg(color.into())
}

pub fn framed(radius: Pixels, color: impl Into<Hsla>, edge: impl Into<Hsla>) -> Div {
    div()
        .rounded(radius)
        .bg(color.into())
        .border_1()
        .border_color(edge.into())
}

#[derive(IntoElement)]
pub struct GPanel {
    radius: f32,
    colors: (Hsla, Option<Hsla>),
    angle: f32,
    rim: Option<Hsla>,
    clipped: bool,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl GPanel {
    pub fn new(radius: f32, color: impl Into<Hsla>) -> Self {
        GPanel {
            radius,
            colors: (color.into(), None),
            angle: 180.,
            rim: None,
            clipped: false,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    pub fn gradient(radius: f32, from: impl Into<Hsla>, to: impl Into<Hsla>) -> Self {
        let mut panel = GPanel::new(radius, from);
        panel.colors.1 = Some(to.into());
        panel
    }

    pub fn angle(mut self, angle: f32) -> Self {
        self.angle = angle;
        self
    }

    pub fn rim(mut self, color: impl Into<Hsla>) -> Self {
        self.rim = Some(color.into());
        self
    }

    pub fn clipped(mut self) -> Self {
        self.clipped = true;
        self
    }
}

impl ParentElement for GPanel {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for GPanel {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for GPanel {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let mut panel = div().rounded(px(self.radius));
        panel = match self.colors {
            (color, None) => panel.bg(color),
            (from, Some(to)) => panel.bg(linear_gradient(
                self.angle,
                linear_color_stop(from, 0.),
                linear_color_stop(to, 1.),
            )),
        };
        panel = panel
            .when(self.clipped, |panel| panel.overflow_hidden())
            .when_some(self.rim, |panel, rim| panel.border_1().border_color(rim));
        panel.style().refine(&self.style);
        panel.children(self.children)
    }
}
