use crate::assets::icon;
use crate::button::ClickHandler;
use crate::hover::GHover;
use crate::keyboard::GReachable;
use crate::theme::{ActiveTheme, GTextExt};
use crate::tokens::text;
use gpui::{
    App, ClickEvent, FontWeight, IntoElement, ParentElement, RenderOnce, Role, SharedString,
    StatefulInteractiveElement, Styled, Window, div, prelude::*, px,
};
use std::rc::Rc;

#[derive(IntoElement)]
pub struct GSuggestion {
    id: SharedString,
    title: SharedString,
    detail: SharedString,
    icon: SharedString,
    done: bool,
    warning: Option<SharedString>,
    accept: Option<ClickHandler>,
    dismiss: Option<(SharedString, ClickHandler)>,
    undo: Option<(SharedString, ClickHandler)>,
}

impl GSuggestion {
    pub fn new(
        id: impl Into<SharedString>,
        title: impl Into<SharedString>,
        detail: impl Into<SharedString>,
    ) -> Self {
        GSuggestion {
            id: id.into(),
            title: title.into(),
            detail: detail.into(),
            icon: "sparkle-fill".into(),
            done: false,
            warning: None,
            accept: None,
            dismiss: None,
            undo: None,
        }
    }

    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = icon.into();
        self
    }

    pub fn done(mut self, done: bool) -> Self {
        self.done = done;
        self
    }

    pub fn warning(mut self, warning: Option<impl Into<SharedString>>) -> Self {
        self.warning = warning.map(Into::into);
        self
    }

    pub fn on_accept(
        mut self,
        accept: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.accept = Some(Rc::new(accept));
        self
    }

    pub fn on_dismiss(
        mut self,
        name: impl Into<SharedString>,
        dismiss: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.dismiss = Some((name.into(), Rc::new(dismiss)));
        self
    }

    pub fn on_undo(
        mut self,
        word: impl Into<SharedString>,
        undo: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.undo = Some((word.into(), Rc::new(undo)));
        self
    }
}

impl RenderOnce for GSuggestion {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let done = self.done;
        let name = SharedString::from(format!("{} : {}", self.title, self.detail));
        let main = div()
            .id(self.id.clone())
            .role(Role::Button)
            .aria_label(name)
            .flex()
            .items_center()
            .gap(px(8.))
            .when_some(self.accept.filter(|_| !done), |main, accept| {
                main.reachable(cx)
                    .cursor_pointer()
                    .on_click(move |event, window, cx| {
                        cx.stop_propagation();
                        accept(event, window, cx);
                    })
            })
            .child(if done {
                icon("check-circle-fill", px(16.), colors.success)
            } else {
                icon(&self.icon, px(16.), colors.accent)
            })
            .child(
                div()
                    .flex()
                    .flex_col()
                    .min_w_0()
                    .child(
                        div()
                            .g_text(text::CAPTION)
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(colors.text_primary)
                            .child(self.title),
                    )
                    .child(
                        div()
                            .g_text(text::CAPTION)
                            .text_color(colors.text_secondary)
                            .line_clamp(2)
                            .child(self.detail),
                    )
                    .children(self.warning.filter(|_| !done).map(|warning| {
                        div()
                            .flex()
                            .items_center()
                            .gap(px(4.))
                            .g_text(text::CAPTION)
                            .text_color(colors.warning_text)
                            .child(icon("warning", px(11.), colors.warning_text))
                            .child(warning)
                    })),
            );
        let second = match (done, self.undo, self.dismiss) {
            (true, Some((word, undo)), _) => Some(
                div()
                    .id(SharedString::from(format!("{}-undo", self.id)))
                    .role(Role::Button)
                    .aria_label(word.clone())
                    .reachable(cx)
                    .px(px(4.))
                    .g_text(text::CAPTION)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(colors.accent_text)
                    .cursor_pointer()
                    .hover_dim()
                    .on_click(move |event, window, cx| {
                        cx.stop_propagation();
                        undo(event, window, cx);
                    })
                    .child(word),
            ),
            (false, _, Some((name, dismiss))) => Some(
                div()
                    .id(SharedString::from(format!("{}-dismiss", self.id)))
                    .role(Role::Button)
                    .aria_label(name)
                    .reachable(cx)
                    .size(px(22.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(6.))
                    .cursor_pointer()
                    .hover_dim()
                    .on_click(move |event, window, cx| {
                        cx.stop_propagation();
                        dismiss(event, window, cx);
                    })
                    .child(icon("x", px(10.), colors.text_secondary)),
            ),
            _ => None,
        };
        div()
            .flex()
            .items_center()
            .gap(px(8.))
            .px(px(10.))
            .py(px(7.))
            .rounded(px(12.))
            .bg(colors.surface)
            .border_1()
            .border_color(colors.hairline)
            .child(main)
            .children(second)
    }
}
