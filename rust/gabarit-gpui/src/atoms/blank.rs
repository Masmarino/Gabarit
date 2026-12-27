use gpui::{App, IntoElement, RenderOnce, StyleRefinement, Styled, Window, div, prelude::*, px};

use crate::theme::{ActiveTheme, alpha};

#[derive(IntoElement)]
pub struct GBlank {
    radius: f32,
    style: StyleRefinement,
}

impl GBlank {
    pub fn new(radius: f32) -> Self {
        GBlank {
            radius,
            style: StyleRefinement::default(),
        }
    }
}

impl Styled for GBlank {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for GBlank {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut blank = div()
            .flex_none()
            .rounded(px(self.radius))
            .bg(alpha(cx.theme().colors.text_discret, 0.12));
        blank.style().refine(&self.style);
        blank
    }
}
