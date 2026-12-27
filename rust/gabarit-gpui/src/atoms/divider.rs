use gpui::{
    App, FontWeight, Hsla, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window,
    div, px,
};

use crate::theme::{ActiveTheme, GTextExt};
use crate::tokens::text;

#[derive(IntoElement)]
pub struct GDivider {
    height: Option<f32>,
    inset: f32,
    color: Option<Hsla>,
    label: Option<SharedString>,
    ink: Option<Hsla>,
    strong: bool,
}

impl GDivider {
    pub fn horizontal() -> Self {
        GDivider {
            height: None,
            inset: 0.,
            color: None,
            label: None,
            ink: None,
            strong: false,
        }
    }

    pub fn vertical(height: f32) -> Self {
        GDivider {
            height: Some(height),
            ..GDivider::horizontal()
        }
    }

    pub fn inset(mut self, inset: f32) -> Self {
        self.inset = inset;
        self
    }

    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn ink(mut self, ink: impl Into<Hsla>, strong: bool) -> Self {
        self.ink = Some(ink.into());
        self.strong = strong;
        self
    }
}

impl RenderOnce for GDivider {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let color = self.color.unwrap_or(colors.hairline);
        if let Some(height) = self.height {
            return div()
                .flex_none()
                .mx(px(self.inset))
                .w(px(1.))
                .h(px(height))
                .bg(color);
        }
        let Some(label) = self.label else {
            return div().mx(px(self.inset)).h(px(1.)).bg(color);
        };
        let line = || div().flex_1().h(px(1.)).bg(color);
        div()
            .w_full()
            .flex()
            .items_center()
            .gap(px(12.))
            .px(px(self.inset))
            .child(line())
            .child(
                div()
                    .g_text(text::CAPTION)
                    .font_weight(if self.strong {
                        FontWeight::SEMIBOLD
                    } else {
                        FontWeight::MEDIUM
                    })
                    .text_color(self.ink.unwrap_or(colors.text_secondary))
                    .child(label),
            )
            .child(line())
    }
}
