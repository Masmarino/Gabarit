use crate::glass::{self, GGlassDensity, GMaterial};
use crate::icon;
use crate::theme::{ActiveTheme, GTextExt};
use crate::tokens::text;
use gpui::{
    AnyElement, App, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div,
    prelude::*, px,
};

#[derive(IntoElement)]
pub struct GComposerClosed {
    icon: Option<&'static str>,
    text: SharedString,
}

impl GComposerClosed {
    pub fn new(text: impl Into<SharedString>) -> Self {
        GComposerClosed {
            icon: None,
            text: text.into(),
        }
    }

    pub fn icon(mut self, icon: &'static str) -> Self {
        self.icon = Some(icon);
        self
    }
}

impl RenderOnce for GComposerClosed {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let color = if self.icon.is_some() {
            colors.text_secondary
        } else {
            colors.text_discret
        };
        div().flex().justify_center().p(px(12.)).child(
            glass::panel(GMaterial::liquid(), 10., cx)
                .flex()
                .items_center()
                .gap(px(8.))
                .px(px(14.))
                .py(px(8.))
                .g_text(text::CALLOUT)
                .text_color(color)
                .children(self.icon.map(|name| icon(name, px(15.), color)))
                .child(self.text),
        )
    }
}

#[derive(IntoElement)]
pub struct GComposerGate {
    icon: &'static str,
    title: SharedString,
    detail: SharedString,
    body: Option<SharedString>,
    children: Vec<AnyElement>,
}

impl GComposerGate {
    pub fn new(
        icon: &'static str,
        title: impl Into<SharedString>,
        detail: impl Into<SharedString>,
    ) -> Self {
        GComposerGate {
            icon,
            title: title.into(),
            detail: detail.into(),
            body: None,
            children: Vec::new(),
        }
    }

    pub fn body(mut self, body: Option<impl Into<SharedString>>) -> Self {
        self.body = body.map(Into::into);
        self
    }
}

impl ParentElement for GComposerGate {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for GComposerGate {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        glass::panel(GMaterial::content(GGlassDensity::Thick), 14., cx)
            .flex()
            .flex_col()
            .gap(px(8.))
            .mx(px(12.))
            .p(px(12.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .child(icon(self.icon, px(18.), colors.accent_text))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .child(div().g_text(text::HEADLINE).child(self.title))
                            .child(
                                div()
                                    .g_text(text::CAPTION)
                                    .text_color(colors.text_secondary)
                                    .child(self.detail),
                            ),
                    ),
            )
            .children(self.body.map(|body| {
                div()
                    .id("g-gate-body")
                    .max_h(px(180.))
                    .overflow_y_scroll()
                    .restrict_scroll_to_axis()
                    .px(px(10.))
                    .py(px(8.))
                    .rounded(px(10.))
                    .bg(colors.track)
                    .g_text(text::CALLOUT)
                    .text_color(colors.text_primary)
                    .child(body)
            }))
            .child(div().flex().justify_end().children(self.children))
    }
}
