use gpui::{
    App, IntoElement, ParentElement, RenderOnce, Role, SharedString, Styled, Window, div,
    prelude::*, px,
};

use crate::avatar::GAvatar;
use crate::theme::{ActiveTheme, GTextExt};
use crate::tokens::{radius, text};

#[derive(IntoElement)]
pub struct GMessageRow {
    index: usize,
    author: SharedString,
    time: SharedString,
    body: SharedString,
    grouped: bool,
}

impl GMessageRow {
    pub fn new(
        index: usize,
        author: impl Into<SharedString>,
        time: impl Into<SharedString>,
        body: impl Into<SharedString>,
    ) -> Self {
        GMessageRow {
            index,
            author: author.into(),
            time: time.into(),
            body: body.into(),
            grouped: false,
        }
    }

    pub fn grouped(mut self, grouped: bool) -> Self {
        self.grouped = grouped;
        self
    }
}

impl RenderOnce for GMessageRow {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let hover = colors.row_hover;
        let label = format!("{}, {}: {}", self.author, self.time, self.body);
        div()
            .id(("g-message", self.index))
            .role(Role::ListItem)
            .aria_label(label)
            .flex()
            .gap(px(12.))
            .w_full()
            .px(px(16.))
            .pt(px(if self.grouped { 2. } else { 10. }))
            .pb(px(2.))
            .rounded(px(radius::ROW))
            .hover(move |style| style.bg(hover))
            .child(div().w(px(36.)).flex_none().when(!self.grouped, |this| {
                this.child(GAvatar::new(self.author.clone()).size(36.))
            }))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .gap(px(2.))
                    .when(!self.grouped, |this| {
                        this.child(
                            div()
                                .flex()
                                .items_baseline()
                                .gap(px(8.))
                                .child(
                                    div()
                                        .g_text(text::HEADLINE)
                                        .text_color(colors.text_primary)
                                        .child(self.author.clone()),
                                )
                                .child(
                                    div()
                                        .g_text(text::CAPTION)
                                        .text_color(colors.text_discret)
                                        .child(self.time.clone()),
                                ),
                        )
                    })
                    .child(
                        div()
                            .g_text(text::BODY)
                            .text_color(colors.text_primary)
                            .child(self.body),
                    ),
            )
    }
}
