use super::RADIUS;
use crate::assets::icon;
use crate::button::ClickHandler;
use crate::hover::GHover;
use crate::theme::{ActiveTheme, alpha};
use crate::tokens::text;
use crate::zoom::{GScaledText, scaled};
use gpui::{
    App, ClickEvent, ElementId, FontWeight, IntoElement, ParentElement, RenderOnce, Role,
    SharedString, StyleRefinement, Styled, Window, div, prelude::*,
};
use std::rc::Rc;

#[derive(IntoElement)]
pub struct GPickerMore {
    id: ElementId,
    label: SharedString,
    scale: f32,
    click: ClickHandler,
    style: StyleRefinement,
}

impl GPickerMore {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        scale: f32,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        GPickerMore {
            id: id.into(),
            label: label.into(),
            scale,
            click: Rc::new(click),
            style: StyleRefinement::default(),
        }
    }
}

impl Styled for GPickerMore {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for GPickerMore {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = scaled(self.scale);
        let colors = cx.theme().colors;
        let click = self.click;
        let mut more = div()
            .id(self.id)
            .role(Role::Button)
            .aria_label(self.label.clone())
            .flex()
            .items_center()
            .justify_center()
            .gap(k(6.))
            .rounded(k(RADIUS))
            .bg(colors.track)
            .g_text_at(self.scale, text::CALLOUT)
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(colors.accent_text)
            .cursor_pointer()
            .hover_veil_of(colors.row_hover)
            .on_click(move |event, window, cx| click(event, window, cx))
            .child(icon("arrow-down", k(13.), colors.accent_text))
            .child(self.label);
        more.style().refine(&self.style);
        more
    }
}

#[derive(IntoElement)]
pub struct GPickerEmpty {
    icon: &'static str,
    title: SharedString,
    detail: SharedString,
    scale: f32,
    style: StyleRefinement,
}

impl GPickerEmpty {
    pub fn new(
        icon: &'static str,
        title: impl Into<SharedString>,
        detail: impl Into<SharedString>,
        scale: f32,
    ) -> Self {
        GPickerEmpty {
            icon,
            title: title.into(),
            detail: detail.into(),
            scale,
            style: StyleRefinement::default(),
        }
    }
}

impl Styled for GPickerEmpty {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for GPickerEmpty {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = scaled(self.scale);
        let colors = cx.theme().colors;
        let mut empty = div()
            .flex()
            .flex_col()
            .items_center()
            .gap(k(6.))
            .px(k(24.))
            .child(
                div()
                    .mb(k(4.))
                    .size(k(52.))
                    .rounded_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(alpha(colors.accent, 0.12))
                    .child(icon(self.icon, k(24.), colors.accent_text)),
            )
            .child(
                div()
                    .text_center()
                    .g_text_at(self.scale, text::HEADLINE)
                    .text_color(colors.ink)
                    .child(self.title),
            )
            .child(
                div()
                    .text_center()
                    .g_text_at(self.scale, text::CALLOUT)
                    .text_color(colors.ink_2)
                    .child(self.detail),
            );
        empty.style().refine(&self.style);
        empty
    }
}
