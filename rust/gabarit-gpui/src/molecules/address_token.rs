use gpui::{
    AnyElement, App, Div, ElementId, IntoElement, ParentElement, RenderOnce, SharedString,
    Stateful, Styled, Window, div, prelude::*, px,
};

use crate::press;
use crate::strip::strip_above;
use crate::theme::{ActiveTheme, GTextExt, alpha};
use crate::tokens::{radius, text};

pub fn header_line(title: impl Into<SharedString>, cx: &App) -> Div {
    strip_above(cx).gap(px(6.)).px(px(14.)).py(px(6.)).child(
        div()
            .w(px(46.))
            .flex_none()
            .g_text(text::SUBHEADLINE)
            .text_color(cx.theme().colors.text_discret)
            .child(title.into()),
    )
}

#[derive(IntoElement)]
pub struct GAddressToken {
    id: SharedString,
    name: SharedString,
    address: Option<SharedString>,
    valid: bool,
    avatar: Option<AnyElement>,
    children: Vec<AnyElement>,
}

impl GAddressToken {
    pub fn new(id: impl Into<SharedString>, name: impl Into<SharedString>) -> Self {
        GAddressToken {
            id: id.into(),
            name: name.into(),
            address: None,
            valid: true,
            avatar: None,
            children: Vec::new(),
        }
    }

    pub fn address(mut self, address: Option<impl Into<SharedString>>) -> Self {
        self.address = address.map(Into::into);
        self
    }

    pub fn valid(mut self, valid: bool) -> Self {
        self.valid = valid;
        self
    }

    pub fn avatar(mut self, avatar: impl IntoElement) -> Self {
        self.avatar = Some(avatar.into_any_element());
        self
    }
}

impl ParentElement for GAddressToken {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for GAddressToken {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let (tint, ink) = if self.valid {
            (colors.accent, colors.text_primary)
        } else {
            (colors.error_text, colors.error_text)
        };
        div()
            .id(self.id)
            .flex()
            .items_center()
            .gap(px(5.))
            .pl(px(3.))
            .pr(px(4.))
            .py(px(2.))
            .rounded_full()
            .bg(alpha(tint, 0.14))
            .children(self.avatar)
            .child(
                div()
                    .g_text(text::SUBHEADLINE)
                    .text_color(ink)
                    .child(self.name),
            )
            .children(self.address.map(|address| {
                div()
                    .g_text(text::CAPTION)
                    .text_color(colors.text_discret)
                    .child(address)
            }))
            .children(self.children)
    }
}

pub fn address_list(cx: &App) -> Div {
    div()
        .p(px(4.))
        .rounded(px(radius::MD))
        .bg(cx.theme().colors.surface)
        .shadow_md()
        .flex()
        .flex_col()
}

pub fn address_row(
    id: impl Into<ElementId>,
    avatar: impl IntoElement,
    name: impl Into<SharedString>,
    address: impl Into<SharedString>,
    cx: &App,
) -> Stateful<Div> {
    let colors = cx.theme().colors;
    let name = name.into();
    press::tinted_row(id, name.clone(), radius::SM, None, colors.hover, cx)
        .flex()
        .items_center()
        .gap(px(10.))
        .px(px(10.))
        .py(px(6.))
        .child(avatar)
        .child(
            div()
                .g_text(text::BODY)
                .text_color(colors.text_primary)
                .child(name),
        )
        .child(
            div()
                .g_text(text::CAPTION)
                .text_color(colors.text_discret)
                .child(address.into()),
        )
}
