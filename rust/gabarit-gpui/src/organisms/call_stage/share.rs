use crate::assets::icon;
use crate::menu::menu_shadow;
use crate::stage;
use crate::theme::GTextExt;
use crate::tokens::text;
use gpui::{
    AnyElement, App, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div, px,
};

#[derive(IntoElement)]
pub struct GOwnShare {
    title: SharedString,
    detail: SharedString,
    actions: Vec<AnyElement>,
}

impl GOwnShare {
    pub fn new(title: impl Into<SharedString>, detail: impl Into<SharedString>) -> Self {
        GOwnShare {
            title: title.into(),
            detail: detail.into(),
            actions: Vec::new(),
        }
    }

    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.actions.push(action.into_any_element());
        self
    }
}

impl RenderOnce for GOwnShare {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(12.))
            .p(px(20.))
            .child(icon("monitor", px(34.), stage::live()))
            .child(
                div()
                    .g_text(text::HEADLINE)
                    .text_color(stage::ink())
                    .child(self.title),
            )
            .child(
                div()
                    .g_text(text::CAPTION)
                    .text_color(stage::ink_3())
                    .child(self.detail),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .justify_center()
                    .gap(px(8.))
                    .children(self.actions),
            )
    }
}

#[derive(IntoElement)]
pub struct GSharePanel {
    width: f32,
    title: SharedString,
    detail: SharedString,
    children: Vec<AnyElement>,
}

impl GSharePanel {
    pub fn new(
        width: f32,
        title: impl Into<SharedString>,
        detail: impl Into<SharedString>,
    ) -> Self {
        GSharePanel {
            width,
            title: title.into(),
            detail: detail.into(),
            children: Vec::new(),
        }
    }
}

impl ParentElement for GSharePanel {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for GSharePanel {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .w(px(self.width))
            .p(px(16.))
            .rounded(px(14.))
            .bg(stage::bar())
            .border_1()
            .border_color(stage::edge())
            .shadow(menu_shadow(true))
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(stage::one_line(
                self.title,
                text::HEADLINE,
                stage::ink(),
                false,
            ))
            .child(
                div()
                    .g_text(text::CAPTION)
                    .text_color(stage::ink_3())
                    .child(self.detail),
            )
            .children(self.children)
    }
}
