use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, FontWeight, IntoElement, ParentElement, RenderOnce, Role,
    SharedString, Styled, Window, div, prelude::*, px,
};

use crate::assets::icon;
use crate::button::ClickHandler;
use crate::theme::{ActiveTheme, GTextExt};
use crate::tokens::text;

#[derive(IntoElement)]
pub struct GDisclosureHeader {
    id: SharedString,
    title: SharedString,
    open: bool,
    caret_after: bool,
    click: Option<ClickHandler>,
    children: Vec<AnyElement>,
}

impl GDisclosureHeader {
    pub fn new(id: impl Into<SharedString>, title: impl Into<SharedString>, open: bool) -> Self {
        GDisclosureHeader {
            id: id.into(),
            title: title.into(),
            open,
            caret_after: false,
            click: None,
            children: Vec::new(),
        }
    }

    pub fn more(mut self) -> Self {
        self.caret_after = true;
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

impl ParentElement for GDisclosureHeader {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for GDisclosureHeader {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let (caret, size) = match (self.caret_after, self.open) {
            (true, true) => ("caret-up", 12.),
            (true, false) => ("caret-down", 12.),
            (false, true) => ("caret-down", 10.),
            (false, false) => ("caret-right", 10.),
        };
        div()
            .id(self.id)
            .role(Role::Button)
            .aria_label(self.title.clone())
            .aria_expanded(self.open)
            .flex()
            .items_center()
            .gap(px(6.))
            .when_some(self.click, |header, click| {
                header
                    .cursor_pointer()
                    .on_click(move |event, window, cx| click(event, window, cx))
            })
            .child(icon(
                caret,
                px(size),
                if self.caret_after {
                    colors.text_secondary
                } else {
                    colors.text_discret
                },
            ))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .g_text(text::CAPTION)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(colors.text_secondary)
                    .child(gpui::Text::new_inaccessible(self.title)),
            )
            .children(self.children)
    }
}

#[derive(IntoElement)]
pub struct GSidebarLabel(SharedString);

impl GSidebarLabel {
    pub fn new(title: impl Into<SharedString>) -> Self {
        GSidebarLabel(title.into())
    }
}

impl RenderOnce for GSidebarLabel {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        div()
            .px(px(10.))
            .pb(px(4.))
            .g_text(text::CAPTION)
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(cx.theme().colors.text_secondary)
            .child(self.0)
    }
}
