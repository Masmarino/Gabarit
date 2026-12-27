use gpui::{
    AnyElement, App, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div,
    prelude::FluentBuilder as _, px,
};

use crate::atoms::icon_tile::GIconTile;
use crate::surfaces::GCard;
use crate::theme::{ActiveTheme, GTextExt, alpha};
use crate::tokens::{radius, text};

#[derive(IntoElement)]
pub struct GInvitationCard {
    title: SharedString,
    lines: Vec<SharedString>,
    note: Option<SharedString>,
    status: Option<(SharedString, bool)>,
    cancelled: bool,
    children: Vec<AnyElement>,
}

impl GInvitationCard {
    pub fn new(title: impl Into<SharedString>) -> Self {
        GInvitationCard {
            title: title.into(),
            lines: Vec::new(),
            note: None,
            status: None,
            cancelled: false,
            children: Vec::new(),
        }
    }

    pub fn line(mut self, line: impl Into<SharedString>) -> Self {
        let line: SharedString = line.into();
        self.lines.extend((!line.is_empty()).then_some(line));
        self
    }

    pub fn note(mut self, note: Option<impl Into<SharedString>>) -> Self {
        self.note = note.map(Into::into);
        self
    }

    pub fn cancelled(mut self, status: impl Into<SharedString>) -> Self {
        self.cancelled = true;
        self.status = Some((status.into(), true));
        self
    }

    pub fn status(mut self, status: impl Into<SharedString>) -> Self {
        self.status = Some((status.into(), false));
        self
    }
}

impl ParentElement for GInvitationCard {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for GInvitationCard {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let details = div()
            .flex()
            .flex_col()
            .gap(px(2.))
            .flex_1()
            .min_w_0()
            .child(
                div()
                    .g_text(text::HEADLINE)
                    .text_color(colors.text_primary)
                    .when(self.cancelled, Styled::line_through)
                    .child(self.title),
            )
            .children(self.lines.into_iter().map(|line| {
                div()
                    .g_text(text::SUBHEADLINE)
                    .text_color(colors.text_secondary)
                    .child(line)
            }))
            .children(self.note.map(|note| {
                div()
                    .g_text(text::CAPTION)
                    .text_color(colors.text_discret)
                    .child(note)
            }));
        GCard::new(cx)
            .flex()
            .flex_col()
            .gap(px(10.))
            .px(px(16.))
            .py(px(14.))
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(px(12.))
                    .child(
                        GIconTile::new("calendar")
                            .size(36.)
                            .radius(radius::SM)
                            .tint(colors.accent_text)
                            .ground(alpha(colors.accent, 0.14)),
                    )
                    .child(details),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(6.))
                    .children(self.status.map(|(status, wrong)| {
                        div()
                            .g_text(text::SUBHEADLINE)
                            .text_color(if wrong {
                                colors.error_text
                            } else {
                                colors.text_secondary
                            })
                            .child(status)
                    }))
                    .children(self.children),
            )
    }
}
