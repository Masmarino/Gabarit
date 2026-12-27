use gpui::{
    App, FontWeight, Hsla, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window,
    div, px,
};

use crate::assets::icon;
use crate::glass::{GMaterial, panel_on};
use crate::theme::{ActiveTheme, GTextExt, alpha};
use crate::tokens::text;

#[derive(IntoElement)]
pub struct GDragPreview {
    label: SharedString,
    icon: Option<SharedString>,
    tint: Option<Hsla>,
}

impl GDragPreview {
    pub fn new(label: impl Into<SharedString>) -> Self {
        GDragPreview {
            label: label.into(),
            icon: None,
            tint: None,
        }
    }

    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn tint(mut self, tint: impl Into<Hsla>) -> Self {
        self.tint = Some(tint.into());
        self
    }
}

impl RenderOnce for GDragPreview {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        match self.tint {
            Some(tint) => panel_on(div(), GMaterial::liquid(), 10., cx)
                .flex()
                .items_center()
                .gap(px(8.))
                .px(px(10.))
                .py(px(7.))
                .border_2()
                .border_color(alpha(tint, 0.9))
                .opacity(0.94)
                .children(self.icon.map(|name| icon(&name, px(14.), tint)))
                .child(
                    div()
                        .max_w(px(180.))
                        .g_text(text::CAPTION)
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(colors.ink)
                        .whitespace_nowrap()
                        .overflow_hidden()
                        .text_ellipsis()
                        .child(self.label),
                ),
            None => div()
                .flex()
                .items_center()
                .gap(px(6.))
                .px(px(12.))
                .py(px(6.))
                .rounded(px(10.))
                .bg(colors.surface)
                .border_1()
                .border_color(colors.hairline)
                .shadow_md()
                .g_text(text::CALLOUT)
                .text_color(colors.text_primary)
                .children(
                    self.icon
                        .map(|name| icon(&name, px(14.), colors.text_secondary)),
                )
                .child(self.label),
        }
    }
}
