use crate::assets::icon;
use crate::button::ClickHandler;
use crate::hover::GHover;
use crate::keyboard::GReachable;
use crate::theme::ActiveTheme;
use crate::tokens::text;
use crate::zoom::{GScaledText, scaled};
use gpui::{
    App, ClickEvent, IntoElement, ParentElement, RenderOnce, Role, SharedString,
    StatefulInteractiveElement, Styled, Window, div, prelude::*,
};
use std::rc::Rc;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GIdeaStyle {
    #[default]
    Card,
    Row,
    Pill,
}

#[derive(IntoElement)]
pub struct GIdea {
    id: SharedString,
    label: SharedString,
    icon: SharedString,
    style: GIdeaStyle,
    scale: f32,
    click: Option<ClickHandler>,
}

impl GIdea {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        GIdea {
            id: id.into(),
            label: label.into(),
            icon: "sparkle-fill".into(),
            style: GIdeaStyle::Card,
            scale: 1.,
            click: None,
        }
    }

    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = icon.into();
        self
    }

    pub fn style(mut self, style: GIdeaStyle) -> Self {
        self.style = style;
        self
    }

    pub fn scale(mut self, scale: f32) -> Self {
        self.scale = scale;
        self
    }

    pub fn on_click(
        mut self,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.click = Some(Rc::new(click));
        self
    }
}

impl RenderOnce for GIdea {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = scaled(self.scale);
        let colors = cx.theme().colors;
        let (gap, side, over, icon_size) = match self.style {
            GIdeaStyle::Card => (8., 12., 8., 13.),
            GIdeaStyle::Row => (12., 14., 11., 16.),
            GIdeaStyle::Pill => (6., 12., 6., 13.),
        };
        let (tint, style) = match self.style {
            GIdeaStyle::Card => (colors.accent, text::CALLOUT),
            GIdeaStyle::Row => (colors.accent_text, text::BODY),
            GIdeaStyle::Pill => (colors.accent_text, text::CALLOUT),
        };
        div()
            .id(self.id)
            .role(Role::Button)
            .aria_label(self.label.clone())
            .reachable(cx)
            .flex()
            .flex_none()
            .items_center()
            .gap(k(gap))
            .px(k(side))
            .py(k(over))
            .when(self.style != GIdeaStyle::Row, |idea| {
                idea.bg(colors.surface)
                    .border(k(1.))
                    .border_color(colors.hairline)
            })
            .when(self.style == GIdeaStyle::Card, |idea| idea.rounded(k(12.)))
            .when(self.style == GIdeaStyle::Pill, |idea| idea.rounded_full())
            .cursor_pointer()
            .hover_veil_of(colors.hover)
            .when_some(self.click, |idea, click| {
                idea.on_click(move |event, window, cx| click(event, window, cx))
            })
            .child(icon(&self.icon, k(icon_size), tint))
            .child(
                div()
                    .map(|label| match self.style {
                        GIdeaStyle::Card => label.flex_1().min_w_0(),
                        GIdeaStyle::Row => label.flex_1().whitespace_nowrap(),
                        GIdeaStyle::Pill => label.whitespace_nowrap(),
                    })
                    .g_text_at(self.scale, style)
                    .text_color(colors.text_primary)
                    .child(self.label),
            )
            .when(self.style == GIdeaStyle::Row, |idea| {
                idea.child(icon("caret-right", k(12.), colors.text_discret))
            })
    }
}
