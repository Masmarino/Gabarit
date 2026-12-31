use super::{floor_row, hash};
use crate::assets::icon;
use crate::badge::GUnreadBadge;
use crate::button::ClickHandler;
use crate::motion::{self, GMotion, GMotionExt as _};
use crate::theme::{ActiveTheme, GTextExt};
use crate::tokens::{radius, text};
use gpui::{
    AnyElement, App, ClickEvent, FontWeight, IntoElement, ParentElement, RenderOnce, SharedString,
    Styled, Window, div, prelude::*, px,
};
use std::rc::Rc;

#[derive(IntoElement)]
pub struct GConversationRow {
    id: SharedString,
    title: SharedString,
    time: SharedString,
    label: Option<SharedString>,
    leading: Option<AnyElement>,
    preview: SharedString,
    rich_preview: Option<AnyElement>,
    typing: Option<SharedString>,
    unread: usize,
    mentioned: bool,
    muted: bool,
    selected: bool,
    click: Option<ClickHandler>,
}

impl GConversationRow {
    pub fn new(
        id: impl Into<SharedString>,
        title: impl Into<SharedString>,
        time: impl Into<SharedString>,
    ) -> Self {
        GConversationRow {
            id: id.into(),
            title: title.into(),
            time: time.into(),
            label: None,
            leading: None,
            preview: SharedString::default(),
            rich_preview: None,
            typing: None,
            unread: 0,
            mentioned: false,
            muted: false,
            selected: false,
            click: None,
        }
    }

    pub fn leading(mut self, avatar: impl IntoElement) -> Self {
        self.leading = Some(avatar.into_any_element());
        self
    }

    pub fn preview(mut self, preview: impl Into<SharedString>) -> Self {
        self.preview = preview.into();
        self
    }

    /// The preview with pictures in it, on one line. `preview` keeps its plain text.
    pub fn rich_preview(mut self, preview: Option<impl IntoElement>) -> Self {
        self.rich_preview = preview.map(IntoElement::into_any_element);
        self
    }

    pub fn typing(mut self, typing: Option<impl Into<SharedString>>) -> Self {
        self.typing = typing.map(Into::into);
        self
    }

    pub fn unread(mut self, count: usize) -> Self {
        self.unread = count;
        self
    }

    pub fn mentioned(mut self, mentioned: bool) -> Self {
        self.mentioned = mentioned;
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

    pub fn on_click(
        mut self,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.click = Some(Rc::new(click));
        self
    }
}

impl RenderOnce for GConversationRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let unread = self.unread > 0;
        let typing = self.typing.is_some();
        let shown = self.typing.clone().unwrap_or_else(|| self.preview.clone());
        let change = hash(&shown);
        let one_line = || div().whitespace_nowrap().overflow_hidden().text_ellipsis();
        let title = div()
            .flex()
            .items_center()
            .gap(px(6.))
            .child(
                one_line()
                    .flex_1()
                    .min_w_0()
                    .g_text(text::HEADLINE)
                    .text_color(colors.text_primary)
                    .child(self.title.clone()),
            )
            .when(self.muted, |row| {
                row.child(icon("bell-slash", px(11.), colors.text_discret))
            })
            .child(
                div()
                    .g_text(text::CAPTION)
                    .text_color(if unread {
                        colors.accent_text
                    } else {
                        colors.text_discret
                    })
                    .when(unread, |time| time.font_weight(FontWeight::SEMIBOLD))
                    .child(self.time),
            );
        let preview = match self.rich_preview {
            Some(rich) => rich,
            None if self.preview.is_empty() => "\u{a0}".into_any_element(),
            None => self.preview.into_any_element(),
        };
        let preview = div()
            .relative()
            .flex_1()
            .min_w_0()
            .g_text(text::CALLOUT)
            .child(
                div()
                    .text_color(colors.text_secondary)
                    .truncate()
                    .when(typing, |line| line.opacity(0.))
                    .child(preview),
            )
            .children(self.typing.map(|typing| {
                one_line()
                    .absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .text_color(colors.accent_text)
                    .child(typing)
            }))
            .g_enter_on_change(
                SharedString::from(format!("{}-preview", self.id)),
                change,
                GMotion::fade().duration(motion::QUICK),
                window,
                cx,
            );
        let badge = div()
            .flex()
            .when(unread, |place| place.child(GUnreadBadge::new(self.unread)))
            .g_enter_on_change(
                SharedString::from(format!("{}-unread", self.id)),
                unread as u64,
                GMotion::pop(),
                window,
                cx,
            );
        let selected = self.selected;
        floor_row(self.id, selected, radius::ROW, window, cx)
            .gap(px(12.))
            .mx(px(8.))
            .px(px(12.))
            .py(px(9.))
            .aria_label(self.label.unwrap_or(self.title))
            .aria_description(shown)
            .cursor_pointer()
            .when_some(self.click, |row, click| {
                row.on_click(move |event, window, cx| click(event, window, cx))
            })
            .children(self.leading)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .gap(px(2.))
                    .child(title)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .child(preview)
                            .when(self.mentioned, |row| {
                                row.child(
                                    div()
                                        .g_text(text::CAPTION)
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(colors.accent_text)
                                        .child("@"),
                                )
                            })
                            .child(badge),
                    ),
            )
    }
}
