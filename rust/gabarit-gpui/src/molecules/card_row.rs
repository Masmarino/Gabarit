use gpui::{
    AnyElement, App, FontWeight, Hsla, IntoElement, ParentElement, RenderOnce, SharedString,
    Styled, Window, div, prelude::*, px,
};

use crate::relief;
use crate::theme::{ActiveTheme, GTextExt};
use crate::tokens::{radius, text};

#[derive(IntoElement)]
pub struct GCardRow {
    id: SharedString,
    title: SharedString,
    strong: bool,
    done: bool,
    details: Vec<(SharedString, Hsla)>,
    note: Option<SharedString>,
    leading: Option<AnyElement>,
    actions: Vec<AnyElement>,
    trailing: Option<AnyElement>,
}

impl GCardRow {
    pub fn new(id: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        GCardRow {
            id: id.into(),
            title: title.into(),
            strong: false,
            done: false,
            details: Vec::new(),
            note: None,
            leading: None,
            actions: Vec::new(),
            trailing: None,
        }
    }

    pub fn strong(mut self) -> Self {
        self.strong = true;
        self
    }

    pub fn done(mut self, done: bool) -> Self {
        self.done = done;
        self
    }

    pub fn detail(mut self, detail: impl Into<SharedString>, color: impl Into<Hsla>) -> Self {
        self.details.push((detail.into(), color.into()));
        self
    }

    pub fn note(mut self, note: Option<impl Into<SharedString>>) -> Self {
        self.note = note.map(Into::into);
        self
    }

    pub fn leading(mut self, leading: impl IntoElement) -> Self {
        self.leading = Some(leading.into_any_element());
        self
    }

    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.actions.push(action.into_any_element());
        self
    }

    pub fn trailing(mut self, trailing: Option<impl IntoElement>) -> Self {
        self.trailing = trailing.map(IntoElement::into_any_element);
        self
    }
}

impl RenderOnce for GCardRow {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let done = self.done;
        relief::card(px(radius::GLASS), cx)
            .id(self.id.clone())
            .group(self.id.clone())
            .flex()
            .items_center()
            .gap(px(12.))
            .px(px(14.))
            .py(px(10.))
            .when(done, |row| row.opacity(0.7))
            .children(self.leading)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .g_text(text::BODY)
                            .when(self.strong, |title| title.font_weight(FontWeight::MEDIUM))
                            .text_color(if done {
                                colors.text_secondary
                            } else {
                                colors.text_primary
                            })
                            .when(done, Styled::line_through)
                            .child(self.title),
                    )
                    .when(!self.details.is_empty(), |column| {
                        column.child(
                            div()
                                .flex()
                                .flex_wrap()
                                .gap_x(px(4.))
                                .g_text(text::CAPTION)
                                .children(self.details.into_iter().enumerate().map(
                                    |(at, (detail, color))| {
                                        div().text_color(color).child(if at == 0 {
                                            detail
                                        } else {
                                            format!("· {detail}").into()
                                        })
                                    },
                                )),
                        )
                    })
                    .children(self.note.map(|note| {
                        div()
                            .g_text(text::CAPTION)
                            .text_color(colors.text_discret)
                            .child(note)
                    })),
            )
            .when(!self.actions.is_empty(), |row| {
                row.child(
                    div()
                        .flex()
                        .gap(px(2.))
                        .invisible()
                        .group_hover(self.id, Styled::visible)
                        .children(self.actions),
                )
            })
            .children(self.trailing)
    }
}
