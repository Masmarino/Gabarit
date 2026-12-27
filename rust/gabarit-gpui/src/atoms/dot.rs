use gpui::{App, Hsla, IntoElement, RenderOnce, Styled, Window, div, prelude::*, px};

use crate::theme::ActiveTheme;

#[derive(IntoElement, Default)]
pub struct GDot {
    size: Option<f32>,
    color: Option<Hsla>,
    rim: Option<(f32, Hsla)>,
}

impl GDot {
    pub fn new() -> Self {
        GDot::default()
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = Some(size);
        self
    }

    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }

    pub fn rim(mut self, width: f32, color: impl Into<Hsla>) -> Self {
        self.rim = Some((width, color.into()));
        self
    }
}

impl RenderOnce for GDot {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = self.color.unwrap_or(cx.theme().colors.accent);
        div()
            .size(px(self.size.unwrap_or(8.)))
            .flex_none()
            .rounded_full()
            .bg(color)
            .when_some(self.rim, |dot, (width, rim)| {
                dot.border(px(width)).border_color(rim)
            })
    }
}
