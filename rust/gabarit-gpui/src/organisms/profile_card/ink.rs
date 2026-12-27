use crate::assets::icon;
use crate::hover::GHover;
use crate::keyboard::GReachable;
use crate::theme::alpha;
use crate::tokens::{GColorRoles, text};
use crate::zoom::{GScaledText, scaled};
use gpui::{
    App, ClickEvent, Div, ElementId, FontWeight, Hsla, IntoElement, ParentElement, Role,
    SharedString, Styled, Window, div, prelude::*, px,
};

#[derive(Clone, Copy)]
pub struct GProfileInk {
    pub colors: GColorRoles<Hsla>,
    pub scale: f32,
}

impl GProfileInk {
    pub fn new(colors: GColorRoles<Hsla>, scale: f32) -> Self {
        GProfileInk { colors, scale }
    }

    pub fn body(&self, words: impl Into<SharedString>) -> Div {
        div()
            .g_text_at(self.scale, text::CALLOUT)
            .text_color(self.colors.text_primary)
            .child(words.into())
    }

    pub fn caption(&self, words: impl Into<SharedString>) -> Div {
        div()
            .g_text_at(self.scale, text::CAPTION)
            .text_color(self.colors.text_secondary)
            .child(words.into())
    }

    pub fn faint(&self, words: impl Into<SharedString>) -> Div {
        self.caption(words).text_color(self.colors.text_discret)
    }

    pub fn error(&self, words: impl Into<SharedString>) -> Div {
        self.caption(words).text_color(self.colors.error)
    }

    pub fn heading(&self, words: impl Into<SharedString>) -> Div {
        self.caption(words).font_weight(FontWeight::SEMIBOLD)
    }

    pub fn section(&self, title: impl Into<SharedString>, gap: f32) -> Div {
        div()
            .flex()
            .flex_col()
            .gap(px(gap * self.scale))
            .child(self.heading(title))
    }

    pub fn card(&self) -> Div {
        let k = scaled(self.scale);
        div()
            .px(k(12.))
            .py(k(10.))
            .rounded(k(12.))
            .bg(alpha(self.colors.track, 0.6))
    }

    pub fn picture_card(&self, picture: impl IntoElement, top: Div, bottom: Div) -> Div {
        self.card()
            .flex()
            .items_center()
            .gap(px(10. * self.scale))
            .child(picture)
            .child(div().flex().flex_col().child(top).child(bottom))
    }

    pub fn icon_square(&self, name: &'static str) -> Div {
        let k = scaled(self.scale);
        div()
            .size(k(40.))
            .rounded(k(8.))
            .bg(alpha(self.colors.text_primary, 0.08))
            .flex()
            .items_center()
            .justify_center()
            .child(icon(name, k(20.), self.colors.text_secondary))
    }

    pub fn disc(&self, drawing: impl IntoElement) -> Div {
        div()
            .size(px(44. * self.scale))
            .rounded_full()
            .bg(alpha(self.colors.text_primary, 0.16))
            .flex()
            .items_center()
            .justify_center()
            .child(drawing)
    }

    pub fn presence(&self, color: impl Into<Hsla>, words: impl Into<SharedString>) -> Div {
        let k = scaled(self.scale);
        div()
            .flex()
            .items_center()
            .gap(k(6.))
            .child(div().size(k(8.)).rounded_full().bg(color.into()))
            .child(self.caption(words))
    }

    pub fn tag(&self, color: impl Into<Hsla>, letters: impl Into<SharedString>, dark: bool) -> Div {
        let k = scaled(self.scale);
        div()
            .flex()
            .items_center()
            .gap(k(4.))
            .h(k(18.))
            .px(k(4.))
            .rounded(k(4.))
            .bg(alpha(
                self.colors.text_primary,
                if dark { 0.12 } else { 0.08 },
            ))
            .child(div().size(k(8.)).rounded_full().bg(color.into()))
            .child(
                div()
                    .text_size(k(12.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(self.colors.text_secondary)
                    .child(letters.into()),
            )
    }

    pub fn marks(&self, marks: impl IntoIterator<Item = (&'static str, Hsla)>) -> Div {
        let k = scaled(self.scale);
        div().flex().mt(k(4.)).child(
            div()
                .flex()
                .items_center()
                .gap(k(6.))
                .px(k(8.))
                .py(k(5.))
                .rounded_full()
                .bg(alpha(self.colors.track, 0.7))
                .children(
                    marks
                        .into_iter()
                        .map(|(name, color)| icon(name, k(15.), color)),
                ),
        )
    }

    pub fn note(&self, words: impl Into<SharedString>) -> Div {
        let k = scaled(self.scale);
        div()
            .flex()
            .items_start()
            .gap(k(8.))
            .p(k(10.))
            .rounded(k(8.))
            .bg(alpha(self.colors.warning, 0.10))
            .child(icon("note", k(13.), self.colors.text_discret))
            .child(self.caption(words))
    }

    pub fn link(
        &self,
        id: impl Into<ElementId>,
        words: impl Into<SharedString>,
        cx: &App,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> impl IntoElement {
        let words = words.into();
        self.heading(words.clone())
            .id(id)
            .role(Role::Button)
            .aria_label(words)
            .reachable(cx)
            .cursor_pointer()
            .hover_dim()
            .on_click(click)
    }
}
