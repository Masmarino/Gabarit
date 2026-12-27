use gpui::{
    AnyElement, App, Hsla, IntoElement, ParentElement, RenderOnce, Styled, Window, div, px,
    transparent_black,
};

#[derive(IntoElement)]
pub struct GRing {
    color: Option<Hsla>,
    gap: f32,
    children: Vec<AnyElement>,
}

impl GRing {
    pub fn new(color: Option<Hsla>) -> Self {
        GRing {
            color,
            gap: 0.,
            children: Vec::new(),
        }
    }

    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }
}

impl ParentElement for GRing {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for GRing {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .flex_none()
            .p(px(self.gap))
            .rounded_full()
            .border_2()
            .border_color(self.color.unwrap_or_else(transparent_black))
            .children(self.children)
    }
}
