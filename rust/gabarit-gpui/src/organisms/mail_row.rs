use gpui::{
    AnyElement, App, Div, ElementId, FontWeight, IntoElement, ParentElement, RenderOnce, Role,
    SharedString, Stateful, Styled, Window, div, prelude::*, px,
};

use crate::assets::icon;
use crate::dot::GDot;
use crate::glass::GMaterial;
use crate::hover::GHover;
use crate::strip::card_line;
use crate::theme::{ActiveTheme, GTextExt};
use crate::tokens::{radius, text};

pub fn mail_row(
    id: impl Into<SharedString>,
    label: impl Into<SharedString>,
    chosen: bool,
    cx: &App,
) -> Stateful<Div> {
    let id = id.into();
    div()
        .id(id.clone())
        .group(id)
        .role(Role::ListItem)
        .aria_label(label)
        .aria_selected(chosen)
        .relative()
        .flex()
        .mx(px(8.))
        .px(px(10.))
        .py(px(10.))
        .rounded(px(radius::ROW))
        .cursor_pointer()
        .map(|row| {
            if chosen {
                row.bg(GMaterial::Selected.tint(cx))
            } else {
                row.hover_veil_of(cx.theme().colors.hover)
            }
        })
}

#[derive(IntoElement)]
pub struct GMailSummary {
    from: SharedString,
    subject: SharedString,
    excerpt: SharedString,
    avatar: Option<AnyElement>,
    unread: bool,
    starred: bool,
    count: u64,
    marks: Vec<(&'static str, bool)>,
    time: SharedString,
    lit: bool,
    folder: Option<SharedString>,
}

impl GMailSummary {
    pub fn new(
        from: impl Into<SharedString>,
        subject: impl Into<SharedString>,
        excerpt: impl Into<SharedString>,
    ) -> Self {
        GMailSummary {
            from: from.into(),
            subject: subject.into(),
            excerpt: excerpt.into(),
            avatar: None,
            unread: false,
            starred: false,
            count: 1,
            marks: Vec::new(),
            time: SharedString::default(),
            lit: false,
            folder: None,
        }
    }

    pub fn avatar(mut self, avatar: impl IntoElement) -> Self {
        self.avatar = Some(avatar.into_any_element());
        self
    }

    pub fn unread(mut self, unread: bool) -> Self {
        self.unread = unread;
        self
    }

    pub fn starred(mut self, starred: bool) -> Self {
        self.starred = starred;
        self
    }

    pub fn count(mut self, count: u64) -> Self {
        self.count = count;
        self
    }

    pub fn mark(mut self, shown: bool, icon: &'static str, warns: bool) -> Self {
        if shown {
            self.marks.push((icon, warns));
        }
        self
    }

    pub fn time(mut self, time: impl Into<SharedString>, lit: bool) -> Self {
        self.time = time.into();
        self.lit = lit;
        self
    }

    pub fn folder(mut self, folder: Option<impl Into<SharedString>>) -> Self {
        self.folder = folder.map(Into::into);
        self
    }
}

impl RenderOnce for GMailSummary {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let unread = self.unread;
        let head = div()
            .flex()
            .items_center()
            .gap(px(6.))
            .when(self.starred, |head| {
                head.child(icon("star-fill", px(12.), colors.warning))
            })
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .g_text(text::BODY)
                    .font_weight(if unread {
                        FontWeight::BOLD
                    } else {
                        FontWeight::MEDIUM
                    })
                    .text_color(colors.text_primary)
                    .child(self.from),
            )
            .when(self.count > 1, |head| {
                head.child(
                    div()
                        .px(px(6.))
                        .rounded_full()
                        .bg(colors.glass_hollow)
                        .g_text(text::CAPTION_2)
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(colors.text_secondary)
                        .child(self.count.to_string()),
                )
            })
            .children(self.marks.into_iter().map(|(name, warns)| {
                icon(
                    name,
                    px(12.),
                    if warns {
                        colors.warning
                    } else {
                        colors.text_discret
                    },
                )
            }))
            .child(
                div()
                    .flex_none()
                    .g_text(text::CAPTION)
                    .text_color(if self.lit {
                        colors.accent_text
                    } else {
                        colors.text_discret
                    })
                    .child(self.time),
            );
        div()
            .flex_1()
            .min_w_0()
            .flex()
            .gap(px(10.))
            .child(
                div()
                    .relative()
                    .flex_none()
                    .children(self.avatar)
                    .when(unread, |place| {
                        place.child(
                            div()
                                .absolute()
                                .top(px(-2.))
                                .left(px(-4.))
                                .child(GDot::new().size(11.).rim(2., colors.background)),
                        )
                    }),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(head)
                    .child(
                        div()
                            .truncate()
                            .g_text(text::SUBHEADLINE)
                            .font_weight(if unread {
                                FontWeight::SEMIBOLD
                            } else {
                                FontWeight::NORMAL
                            })
                            .text_color(colors.text_primary)
                            .child(self.subject),
                    )
                    .child(
                        div()
                            .g_text(text::SUBHEADLINE)
                            .text_color(colors.text_discret)
                            .line_clamp(2)
                            .text_ellipsis()
                            .child(self.excerpt),
                    )
                    .children(self.folder.map(|folder| {
                        div()
                            .flex()
                            .items_center()
                            .gap(px(4.))
                            .child(icon("folder", px(11.), colors.text_discret))
                            .child(
                                div()
                                    .g_text(text::CAPTION_2)
                                    .text_color(colors.text_discret)
                                    .child(folder),
                            )
                    })),
            )
    }
}

#[allow(clippy::too_many_arguments)]
pub fn folded_mail(
    id: impl Into<ElementId>,
    avatar: impl IntoElement,
    from: impl Into<SharedString>,
    excerpt: impl Into<SharedString>,
    time: impl Into<SharedString>,
    starred: bool,
    parted: bool,
    cx: &App,
) -> Stateful<Div> {
    let colors = cx.theme().colors;
    let from = from.into();
    card_line(id, from.clone(), usize::from(parted), usize::MAX, 0., cx)
        .flex()
        .items_center()
        .gap(px(10.))
        .px(px(16.))
        .py(px(9.))
        .child(avatar)
        .when(starred, |line| {
            line.child(icon("star-fill", px(11.), colors.warning))
        })
        .child(
            div()
                .flex_none()
                .g_text(text::SUBHEADLINE)
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(colors.text_primary)
                .child(from),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .g_text(text::SUBHEADLINE)
                .text_color(colors.text_discret)
                .child(excerpt.into()),
        )
        .child(
            div()
                .flex_none()
                .g_text(text::CAPTION)
                .text_color(colors.text_discret)
                .child(time.into()),
        )
}
