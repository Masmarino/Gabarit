use crate::button::ClickHandler;
use crate::hover::GHover;
use crate::keyboard::GReachable;
use crate::theme::{ActiveTheme, GTextExt};
use crate::tokens::text;
use crate::tooltip::GTooltip;
use gpui::{
    AnyElement, App, ClickEvent, FontWeight, IntoElement, ParentElement, RenderOnce, Role,
    SharedString, Styled, Window, div, prelude::*, px,
};
use std::rc::Rc;

#[derive(IntoElement)]
pub struct GEmojiCell {
    id: SharedString,
    label: SharedString,
    picture: AnyElement,
    size: f32,
    tip: Option<SharedString>,
    click: Option<ClickHandler>,
}

impl GEmojiCell {
    pub fn new(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        picture: impl IntoElement,
    ) -> Self {
        GEmojiCell {
            id: id.into(),
            label: label.into(),
            picture: picture.into_any_element(),
            size: 38.,
            tip: None,
            click: None,
        }
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    pub fn tooltip(mut self, tip: impl Into<SharedString>) -> Self {
        self.tip = Some(tip.into());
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

impl RenderOnce for GEmojiCell {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        div()
            .id(self.id)
            .role(Role::Button)
            .aria_label(self.label)
            .reachable(cx)
            .size(px(self.size))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .rounded(px(if self.size > 40. { 10. } else { 8. }))
            .text_size(px(22.))
            .cursor_pointer()
            .hover_veil_of(colors.row_hover)
            .when_some(self.tip, |cell, tip| {
                cell.tooltip(move |_, cx| cx.new(|_| GTooltip::new(tip.clone())).into())
            })
            .when_some(self.click, |cell, click| {
                cell.on_click(move |event, window, cx| click(event, window, cx))
            })
            .child(self.picture)
    }
}

#[derive(IntoElement)]
pub struct GEmojiSection {
    title: SharedString,
    cells: Vec<GEmojiCell>,
}

impl GEmojiSection {
    pub fn new(title: impl Into<SharedString>, cells: Vec<GEmojiCell>) -> Self {
        GEmojiSection {
            title: title.into(),
            cells,
        }
    }
}

impl RenderOnce for GEmojiSection {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap(px(2.))
            .child(
                div()
                    .g_text(text::CAPTION)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(cx.theme().colors.text_discret)
                    .child(self.title),
            )
            .child(div().flex().flex_wrap().children(self.cells))
    }
}

#[derive(IntoElement)]
pub struct GReactionRow {
    photo: AnyElement,
    name: SharedString,
    detail: Option<SharedString>,
    picture: AnyElement,
    action: Option<AnyElement>,
}

impl GReactionRow {
    pub fn new(
        photo: impl IntoElement,
        name: impl Into<SharedString>,
        picture: impl IntoElement,
    ) -> Self {
        GReactionRow {
            photo: photo.into_any_element(),
            name: name.into(),
            detail: None,
            picture: picture.into_any_element(),
            action: None,
        }
    }

    pub fn detail(mut self, detail: Option<impl Into<SharedString>>) -> Self {
        self.detail = detail.map(Into::into);
        self
    }

    pub fn action(mut self, action: Option<impl IntoElement>) -> Self {
        self.action = action.map(|a| a.into_any_element());
        self
    }
}

impl RenderOnce for GReactionRow {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        div()
            .flex()
            .items_center()
            .gap(px(12.))
            .pl(px(14.))
            .pr(px(if self.action.is_some() { 6. } else { 14. }))
            .h(px(52.))
            .child(self.photo)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .g_text(text::HEADLINE)
                            .text_color(colors.text_primary)
                            .truncate()
                            .child(self.name),
                    )
                    .children(self.detail.map(|detail| {
                        div()
                            .g_text(text::CAPTION)
                            .text_color(colors.text_secondary)
                            .child(detail)
                    })),
            )
            .child(self.picture)
            .children(self.action)
    }
}
