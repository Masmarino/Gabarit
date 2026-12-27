use super::floor_row;
use crate::assets::icon;
use crate::button::ClickHandler;
use crate::motion::{GMotion, GMotionExt as _};
use crate::theme::{ActiveTheme, GTextExt};
use crate::tokens::{radius, text};
use gpui::{
    AnyElement, App, ClickEvent, FontWeight, IntoElement, ParentElement, RenderOnce, SharedString,
    Styled, Window, div, prelude::*, px,
};
use std::rc::Rc;

#[derive(IntoElement)]
pub struct GConversationTile {
    id: SharedString,
    title: SharedString,
    label: Option<SharedString>,
    description: SharedString,
    picture: AnyElement,
    picture_size: f32,
    size: (f32, f32),
    unread: bool,
    muted: bool,
    selected: bool,
    click: Option<ClickHandler>,
}

impl GConversationTile {
    pub fn new(
        id: impl Into<SharedString>,
        title: impl Into<SharedString>,
        picture: impl IntoElement,
        picture_size: f32,
        size: (f32, f32),
    ) -> Self {
        GConversationTile {
            id: id.into(),
            title: title.into(),
            label: None,
            description: SharedString::default(),
            picture: picture.into_any_element(),
            picture_size,
            size,
            unread: false,
            muted: false,
            selected: false,
            click: None,
        }
    }

    pub fn unread(mut self, unread: bool) -> Self {
        self.unread = unread;
        self
    }

    pub fn muted(mut self, muted: bool) -> Self {
        self.muted = muted;
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = description.into();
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

impl RenderOnce for GConversationTile {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let dot = div()
            .flex()
            .when(self.unread, |place| {
                place.child(
                    div()
                        .size(px(16. + 2.5))
                        .rounded_full()
                        .bg(colors.accent)
                        .border(px(2.5))
                        .border_color(colors.background),
                )
            })
            .g_enter_on_change(
                SharedString::from(format!("{}-unread", self.id)),
                self.unread as u64,
                GMotion::pop(),
                window,
                cx,
            );
        let name = div()
            .flex()
            .items_center()
            .justify_center()
            .gap(px(3.))
            .max_w_full()
            .min_w_0()
            .px(px(4.))
            .when(self.muted, |name| {
                name.child(icon("bell-slash", px(9.), colors.text_discret))
            })
            .child(
                div()
                    .min_w_0()
                    .g_text(text::CAPTION)
                    .line_height(px(14.))
                    .font_weight(if self.unread {
                        FontWeight::BOLD
                    } else {
                        FontWeight::MEDIUM
                    })
                    .text_color(colors.text_primary)
                    .truncate()
                    .child(self.title.clone()),
            );
        let selected = self.selected;
        floor_row(self.id, selected, radius::MD, window, cx)
            .flex_col()
            .flex_none()
            .justify_center()
            .gap(px(6.))
            .w(px(self.size.0))
            .h(px(self.size.1))
            .aria_label(self.label.unwrap_or(self.title))
            .aria_description(self.description)
            .cursor_pointer()
            .when_some(self.click, |tile, click| {
                tile.on_click(move |event, window, cx| click(event, window, cx))
            })
            .child(
                div()
                    .relative()
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .size(px(self.picture_size + 4.))
                    .child(self.picture)
                    // An entrance moves an element from its own place.
                    .child(div().absolute().top(px(-1.25)).left(px(-1.25)).child(dot)),
            )
            .child(name)
    }
}
