use gpui::{App, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div, px};

use crate::assets::icon;
use crate::glass::{GMaterial, glass_on};
use crate::theme::{ActiveTheme, GTextExt};
use crate::tokens::{radius, text};

#[derive(IntoElement)]
pub struct GPageBand {
    icon: &'static str,
    title: SharedString,
    summary: SharedString,
    radius: f32,
    top: f32,
}

impl GPageBand {
    pub fn new(
        icon: &'static str,
        title: impl Into<SharedString>,
        summary: impl Into<SharedString>,
    ) -> Self {
        GPageBand {
            icon,
            title: title.into(),
            summary: summary.into(),
            radius: 0.,
            top: 6.,
        }
    }

    pub fn rounded(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }
}

impl RenderOnce for GPageBand {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let frame = cx.theme().bars;
        let square = glass_on(div(), GMaterial::liquid(), px(radius::ROW), cx);
        div()
            .flex()
            .items_center()
            .gap(px(14.))
            .w_full()
            .px(px(20.))
            .pt(px(self.top))
            .pb(px(18.))
            .rounded(px(self.radius))
            .child(
                square
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .size(px(48.))
                    .child(icon(self.icon, px(22.), frame.text)),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(3.))
                    .child(
                        div()
                            .g_text(text::TITLE_2)
                            .text_color(frame.text)
                            .child(self.title),
                    )
                    .child(
                        div()
                            .g_text(text::SUBHEADLINE)
                            .text_color(frame.text_secondary)
                            .child(self.summary),
                    ),
            )
    }
}
