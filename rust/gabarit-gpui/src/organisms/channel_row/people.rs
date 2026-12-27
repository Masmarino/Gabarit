use super::chosen;
use crate::assets::icon;
use crate::button::ClickHandler;
use crate::hover::GHover;
use crate::keyboard::GReachable;
use crate::theme::{ActiveTheme, GTextExt, alpha};
use crate::tokens::text;
use gpui::{
    AnyElement, App, ClickEvent, IntoElement, ParentElement, RenderOnce, Role, SharedString,
    Styled, Window, div, linear_color_stop, linear_gradient, prelude::*, px,
};
use std::rc::Rc;

#[derive(IntoElement)]
pub struct GVoicePresenceRow {
    id: SharedString,
    name: SharedString,
    label: Option<SharedString>,
    photo: AnyElement,
    speaking: bool,
    live: bool,
    marks: Vec<(&'static str, bool)>,
}

impl GVoicePresenceRow {
    pub fn new(
        id: impl Into<SharedString>,
        name: impl Into<SharedString>,
        photo: impl IntoElement,
    ) -> Self {
        GVoicePresenceRow {
            id: id.into(),
            name: name.into(),
            label: None,
            photo: photo.into_any_element(),
            speaking: false,
            live: false,
            marks: Vec::new(),
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn speaking(mut self, speaking: bool) -> Self {
        self.speaking = speaking;
        self
    }

    pub fn live(mut self, live: bool) -> Self {
        self.live = live;
        self
    }

    pub fn mark(mut self, shown: bool, icon: &'static str, off: bool) -> Self {
        self.marks.extend(shown.then_some((icon, off)));
        self
    }
}

impl RenderOnce for GVoicePresenceRow {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        div()
            .id(self.id)
            .role(Role::ListItem)
            .aria_label(self.label.unwrap_or(self.name.clone()))
            .flex()
            .items_center()
            .gap(px(8.))
            .ml(px(36.))
            .mr(px(12.))
            .my(px(1.))
            .px(px(8.))
            .py(px(4.))
            .rounded(px(8.))
            .when(self.live, |row| {
                row.bg(linear_gradient(
                    90.,
                    linear_color_stop(alpha(colors.success, 0.25), 0.),
                    linear_color_stop(alpha(colors.info, 0.12), 1.),
                ))
            })
            .child(
                div()
                    .relative()
                    .flex_none()
                    .size(px(20.))
                    .child(self.photo)
                    .when(self.speaking, |photo| {
                        photo.child(
                            div()
                                .absolute()
                                .top(px(-2.))
                                .left(px(-2.))
                                .size(px(24.))
                                .rounded_full()
                                .border_2()
                                .border_color(colors.success_text),
                        )
                    }),
            )
            .child(
                div()
                    .flex_1()
                    .g_text(text::CALLOUT)
                    .text_color(colors.text_primary)
                    .child(self.name),
            )
            .children(self.marks.into_iter().map(|(name, off)| {
                icon(
                    name,
                    px(13.),
                    if off {
                        colors.error_text
                    } else {
                        colors.text_secondary
                    },
                )
            }))
    }
}

#[derive(IntoElement)]
pub struct GPersonRow {
    id: SharedString,
    name: SharedString,
    detail: SharedString,
    time: SharedString,
    label: Option<SharedString>,
    photo: AnyElement,
    lively: bool,
    muted: bool,
    selected: bool,
    badge: Option<AnyElement>,
    click: Option<ClickHandler>,
}

impl GPersonRow {
    pub fn new(
        id: impl Into<SharedString>,
        name: impl Into<SharedString>,
        detail: impl Into<SharedString>,
        time: impl Into<SharedString>,
        photo: impl IntoElement,
    ) -> Self {
        GPersonRow {
            id: id.into(),
            name: name.into(),
            detail: detail.into(),
            time: time.into(),
            label: None,
            photo: photo.into_any_element(),
            lively: false,
            muted: false,
            selected: false,
            badge: None,
            click: None,
        }
    }

    pub fn lively(mut self, lively: bool) -> Self {
        self.lively = lively;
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

    pub fn badge(mut self, badge: Option<impl IntoElement>) -> Self {
        self.badge = badge.map(|b| b.into_any_element());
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

impl RenderOnce for GPersonRow {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let ground = chosen(cx);
        div()
            .id(self.id)
            .role(Role::ListItem)
            .aria_label(self.label.unwrap_or(self.name.clone()))
            .aria_description(self.detail.clone())
            .aria_selected(self.selected)
            .reachable(cx)
            .flex()
            .items_center()
            .gap(px(10.))
            .mx(px(8.))
            .px(px(8.))
            .py(px(7.))
            .rounded(px(12.))
            .when(self.selected, |row| row.bg(ground))
            .cursor_pointer()
            .hover_dim()
            .when_some(self.click, |row, click| {
                row.on_click(move |event, window, cx| click(event, window, cx))
            })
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
                            .child(self.name),
                    )
                    .child(
                        div()
                            .g_text(text::CAPTION)
                            .text_color(if self.lively {
                                colors.success_text
                            } else {
                                colors.text_secondary
                            })
                            .truncate()
                            .child(self.detail),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_end()
                    .gap(px(3.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(4.))
                            .when(self.muted, |row| {
                                row.child(icon("bell-slash", px(11.), colors.text_discret))
                            })
                            .child(
                                div()
                                    .g_text(text::CAPTION)
                                    .text_color(colors.text_discret)
                                    .child(self.time),
                            ),
                    )
                    .children(self.badge),
            )
    }
}
