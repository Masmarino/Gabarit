use gpui::{
    AnyElement, App, FontWeight, Hsla, IntoElement, ParentElement, RenderOnce, SharedString,
    Styled, Window, div, px,
};

use crate::theme::{ActiveTheme, GTextExt};
use crate::tokens::{radius, text};

#[derive(IntoElement)]
pub struct GSectionHeader {
    title: SharedString,
    counts: Vec<(SharedString, Hsla)>,
    children: Vec<AnyElement>,
}

impl GSectionHeader {
    pub fn new(title: impl Into<SharedString>) -> Self {
        GSectionHeader {
            title: title.into(),
            counts: Vec::new(),
            children: Vec::new(),
        }
    }

    pub fn count(mut self, count: impl Into<SharedString>, color: impl Into<Hsla>) -> Self {
        self.counts.push((count.into(), color.into()));
        self
    }
}

impl ParentElement for GSectionHeader {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for GSectionHeader {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .gap(px(10.))
            .min_h(px(28.))
            .child(
                div()
                    .g_text(text::TITLE_3)
                    .text_color(cx.theme().colors.text_primary)
                    .child(self.title),
            )
            .children(
                self.counts.into_iter().map(|(count, color)| {
                    div().g_text(text::CALLOUT).text_color(color).child(count)
                }),
            )
            .child(div().flex_1())
            .children(self.children)
    }
}

#[derive(IntoElement)]
pub struct GSelectionBar {
    label: SharedString,
    children: Vec<AnyElement>,
}

impl GSelectionBar {
    pub fn new(label: impl Into<SharedString>) -> Self {
        GSelectionBar {
            label: label.into(),
            children: Vec::new(),
        }
    }
}

impl ParentElement for GSelectionBar {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for GSelectionBar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        div()
            .px(px(12.))
            .py(px(6.))
            .rounded(px(radius::MD))
            .bg(colors.glass_hollow)
            .flex()
            .items_center()
            .gap(px(2.))
            .child(
                div()
                    .flex_1()
                    .g_text(text::SUBHEADLINE)
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(colors.text_primary)
                    .child(self.label),
            )
            .children(self.children)
    }
}
