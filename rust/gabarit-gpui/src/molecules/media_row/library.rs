use super::titles;
use crate::artwork::GArtwork;
use crate::assets::icon;
use crate::button::ClickHandler;
use crate::hover::GHover;
use crate::keyboard::GReachable;
use crate::theme::{ActiveTheme, GTextExt};
use crate::tokens::text;
use gpui::{
    App, ClickEvent, IntoElement, ParentElement, RenderOnce, Role, SharedString, Styled, Window,
    div, prelude::*, px,
};
use std::rc::Rc;

#[derive(IntoElement)]
pub struct GLibraryRow {
    id: SharedString,
    icon: &'static str,
    title: SharedString,
    click: Option<ClickHandler>,
}

impl GLibraryRow {
    pub fn new(
        id: impl Into<SharedString>,
        icon: &'static str,
        title: impl Into<SharedString>,
    ) -> Self {
        GLibraryRow {
            id: id.into(),
            icon,
            title: title.into(),
            click: None,
        }
    }

    pub fn on_click(
        mut self,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.click = Some(Rc::new(click));
        self
    }
}

impl RenderOnce for GLibraryRow {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        div()
            .id(self.id)
            .role(Role::Button)
            .aria_label(self.title.clone())
            .reachable(cx)
            .flex()
            .items_center()
            .gap(px(14.))
            .py(px(12.))
            .hover_wide(cx)
            .cursor_pointer()
            .when_some(self.click, |row, click| {
                row.on_click(move |event, window, cx| click(event, window, cx))
            })
            .child(div().w(px(28.)).flex().justify_center().child(icon(
                self.icon,
                px(18.),
                colors.accent,
            )))
            .child(
                div()
                    .flex_1()
                    .g_text(text::TITLE_3)
                    .text_color(colors.text_primary)
                    .child(self.title),
            )
            .child(icon("caret-right", px(12.), colors.text_secondary))
    }
}

#[derive(IntoElement)]
pub struct GMediaRow {
    id: SharedString,
    title: SharedString,
    subtitle: SharedString,
    artwork: GArtwork,
    click: Option<ClickHandler>,
}

impl GMediaRow {
    pub fn new(
        id: impl Into<SharedString>,
        title: impl Into<SharedString>,
        subtitle: impl Into<SharedString>,
        artwork: GArtwork,
    ) -> Self {
        GMediaRow {
            id: id.into(),
            title: title.into(),
            subtitle: subtitle.into(),
            artwork,
            click: None,
        }
    }

    pub fn on_click(
        mut self,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.click = Some(Rc::new(click));
        self
    }
}

impl RenderOnce for GMediaRow {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        div()
            .id(self.id)
            .role(Role::Button)
            .aria_label(SharedString::from(format!(
                "{}, {}",
                self.title, self.subtitle
            )))
            .reachable(cx)
            .flex()
            .items_center()
            .gap(px(12.))
            .py(px(4.))
            .hover_wide(cx)
            .cursor_pointer()
            .when_some(self.click, |row, click| {
                row.on_click(move |event, window, cx| click(event, window, cx))
            })
            .child(self.artwork)
            .child(titles(
                self.title,
                colors.text_primary,
                self.subtitle,
                colors.text_secondary,
            ))
            .child(icon("caret-right", px(12.), colors.text_secondary))
    }
}
