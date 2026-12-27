use super::titles;
use crate::artwork::GArtwork;
use crate::assets::icon;
use crate::button::ClickHandler;
use crate::hover::GHover;
use crate::keyboard::GReachable;
use crate::theme::{ActiveTheme, GTextExt, black, white};
use crate::tokens::{radius, text};
use gpui::{
    AnyElement, App, ClickEvent, FontWeight, IntoElement, ParentElement, RenderOnce, Role,
    SharedString, Styled, Window, div, prelude::*, px,
};
use std::rc::Rc;

enum Head {
    Number(SharedString),
    Cover(Box<GArtwork>, Option<SharedString>),
}

#[derive(IntoElement)]
pub struct GTrackRow {
    id: SharedString,
    head: Head,
    title: SharedString,
    subtitle: SharedString,
    duration: SharedString,
    playing: bool,
    click: Option<ClickHandler>,
}

impl GTrackRow {
    fn of(
        id: impl Into<SharedString>,
        head: Head,
        title: impl Into<SharedString>,
        subtitle: impl Into<SharedString>,
    ) -> Self {
        GTrackRow {
            id: id.into(),
            head,
            title: title.into(),
            subtitle: subtitle.into(),
            duration: SharedString::default(),
            playing: false,
            click: None,
        }
    }

    pub fn numbered(
        id: impl Into<SharedString>,
        number: impl Into<SharedString>,
        title: impl Into<SharedString>,
        subtitle: impl Into<SharedString>,
    ) -> Self {
        GTrackRow::of(id, Head::Number(number.into()), title, subtitle)
    }

    pub fn covered(
        id: impl Into<SharedString>,
        cover: GArtwork,
        rank: Option<impl Into<SharedString>>,
        title: impl Into<SharedString>,
        subtitle: impl Into<SharedString>,
    ) -> Self {
        GTrackRow::of(
            id,
            Head::Cover(Box::new(cover), rank.map(Into::into)),
            title,
            subtitle,
        )
    }

    pub fn duration(mut self, duration: impl Into<SharedString>) -> Self {
        self.duration = duration.into();
        self
    }

    pub fn playing(mut self, playing: bool) -> Self {
        self.playing = playing;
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

impl RenderOnce for GTrackRow {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let playing = self.playing;
        let group = self.id.clone();
        let numbered = matches!(self.head, Head::Number(_));
        let middle = || {
            div()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
        };
        let head: AnyElement = match self.head {
            Head::Number(number) => div()
                .relative()
                .w(px(24.))
                .h(px(16.))
                .flex()
                .justify_center()
                .map(|head| {
                    if playing {
                        return head.child(icon("waveform", px(13.), colors.accent_text));
                    }
                    head.child(
                        div()
                            .g_text(text::CALLOUT)
                            .text_color(colors.text_discret)
                            .group_hover(group.clone(), Styled::invisible)
                            .child(number),
                    )
                    .child(
                        middle()
                            .invisible()
                            .group_hover(group.clone(), Styled::visible)
                            .child(icon("play-fill", px(11.), colors.text_primary)),
                    )
                })
                .into_any_element(),
            Head::Cover(cover, rank) => cover
                .child(
                    middle()
                        .rounded(px(4.))
                        .bg(black(0.35))
                        .when(!playing, |veil| {
                            veil.invisible().group_hover(group.clone(), Styled::visible)
                        })
                        .child(icon(
                            if playing { "waveform" } else { "play-fill" },
                            px(12.),
                            white(1.),
                        )),
                )
                .children(rank.map(|rank| {
                    div()
                        .absolute()
                        .top(px(-2.))
                        .left(px(-2.))
                        .size(px(18.))
                        .rounded_full()
                        .bg(black(0.6))
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(px(10.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(white(1.))
                        .child(rank)
                }))
                .into_any_element(),
        };
        div()
            .id(self.id.clone())
            .role(Role::ListItem)
            .aria_label(SharedString::from(format!(
                "{}, {}",
                self.title, self.subtitle
            )))
            .reachable(cx)
            .group(self.id)
            .flex()
            .items_center()
            .gap(px(12.))
            .px(px(10.))
            .min_h(px(if numbered { 40. } else { 52. }))
            .rounded(px(radius::SM))
            .hover_veil_of(colors.row_hover)
            .cursor_pointer()
            .when_some(self.click, |row, click| {
                row.on_click(move |event, window, cx| click(event, window, cx))
            })
            .child(head)
            .child(titles(
                self.title,
                if playing {
                    colors.accent_text
                } else {
                    colors.text_primary
                },
                self.subtitle,
                colors.text_discret,
            ))
            .child(
                div()
                    .w(px(52.))
                    .flex()
                    .justify_end()
                    .g_text(text::CALLOUT)
                    .text_color(colors.text_discret)
                    .child(self.duration),
            )
    }
}

#[derive(IntoElement)]
pub struct GQueueRow {
    id: SharedString,
    title: SharedString,
    subtitle: SharedString,
    artwork: GArtwork,
    current: bool,
    click: Option<ClickHandler>,
}

impl GQueueRow {
    pub fn new(
        id: impl Into<SharedString>,
        title: impl Into<SharedString>,
        subtitle: impl Into<SharedString>,
        artwork: GArtwork,
        current: bool,
    ) -> Self {
        GQueueRow {
            id: id.into(),
            title: title.into(),
            subtitle: subtitle.into(),
            artwork,
            current,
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

impl RenderOnce for GQueueRow {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let accent = cx.theme().colors.accent;
        div()
            .id(self.id)
            .role(Role::ListItem)
            .aria_label(SharedString::from(format!(
                "{}, {}",
                self.title, self.subtitle
            )))
            .aria_selected(self.current)
            .reachable(cx)
            .flex()
            .items_center()
            .gap(px(12.))
            .px(px(6.))
            .py(px(4.))
            .rounded(px(8.))
            .hover_veil_of(white(0.12))
            .cursor_pointer()
            .when_some(self.click, |row, click| {
                row.on_click(move |event, window, cx| click(event, window, cx))
            })
            .child(self.artwork)
            .child(titles(
                self.title,
                if self.current { accent } else { white(1.) },
                self.subtitle,
                white(0.6),
            ))
            .when(self.current, |row| {
                row.child(icon("waveform", px(15.), accent))
            })
    }
}
