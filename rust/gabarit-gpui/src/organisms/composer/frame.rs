use crate::GIconButton;
use crate::button::ClickHandler;
use crate::glass::{self, GMaterial};
use crate::hover::GHoverBox as _;
use crate::icon;
use crate::motion::{self, GMotion, GMotionExt};
use crate::text_field::{GFieldFrame, GTextInput};
use crate::theme::{ActiveTheme, GTextExt};
use crate::tokens::text;
use gpui::{
    AnyElement, App, ClickEvent, Entity, FontWeight, Hsla, IntoElement, ParentElement, RenderOnce,
    SharedString, Styled, Window, div, prelude::FluentBuilder as _, px,
};
use std::rc::Rc;

/// The line one writes on. All its pieces are opaque: the messages pass beneath them (`GLongList::insets`).
#[derive(IntoElement, Default)]
pub struct GComposer {
    children: Vec<AnyElement>,
}

impl GComposer {
    pub fn new() -> Self {
        Self::default()
    }
}

impl ParentElement for GComposer {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for GComposer {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .flex()
            .items_end()
            .gap(px(8.))
            .px(px(12.))
            .children(self.children)
    }
}

#[derive(IntoElement)]
pub struct GComposerField {
    field: Entity<GTextInput>,
    height: f32,
    radius: f32,
    children: Vec<AnyElement>,
}

impl GComposerField {
    pub fn new(field: Entity<GTextInput>, height: f32, radius: f32) -> Self {
        GComposerField {
            field,
            height,
            radius,
            children: Vec::new(),
        }
    }
}

impl ParentElement for GComposerField {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for GComposerField {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        glass::panel_on(div().relative(), GMaterial::liquid(), self.radius, cx)
            .hovered_box(px(self.radius), cx)
            .focuses(&self.field, cx)
            .w_full()
            .min_w_0()
            .min_h(px(self.height))
            .flex()
            .items_center()
            .px(px(16.))
            .py(px(6.))
            .child(GFieldFrame::new(self.field.clone()).bare())
            .children(self.children)
    }
}

#[derive(IntoElement)]
pub struct GComposerContext {
    key: SharedString,
    icon: &'static str,
    title: SharedString,
    excerpt: AnyElement,
    cancel: SharedString,
    close: Option<ClickHandler>,
}

impl GComposerContext {
    pub fn new(
        key: impl Into<SharedString>,
        icon: &'static str,
        title: impl Into<SharedString>,
        excerpt: impl IntoElement,
    ) -> Self {
        GComposerContext {
            key: key.into(),
            icon,
            title: title.into(),
            excerpt: excerpt.into_any_element(),
            cancel: "Cancel".into(),
            close: None,
        }
    }

    pub fn on_cancel(
        mut self,
        label: impl Into<SharedString>,
        close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.cancel = label.into();
        self.close = Some(Rc::new(close));
        self
    }
}

impl RenderOnce for GComposerContext {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        glass::panel(GMaterial::liquid(), 10., cx)
            .flex()
            .items_center()
            .gap(px(10.))
            .mx(px(14.))
            .mb(px(6.))
            .px(px(12.))
            .py(px(7.))
            .child(div().w(px(3.)).h(px(30.)).rounded_full().bg(colors.accent))
            .child(icon(self.icon, px(15.), colors.accent_text))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .g_text(text::CAPTION)
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(colors.accent_text)
                            .child(self.title),
                    )
                    .child(
                        div()
                            .g_text(text::CALLOUT)
                            .text_color(colors.text_secondary)
                            .whitespace_nowrap()
                            .overflow_hidden()
                            .text_ellipsis()
                            .child(self.excerpt),
                    ),
            )
            .children(self.close.map(|close| {
                GIconButton::new("g-context-cancel", "x", self.cancel)
                    .size(24.)
                    .on_click(move |event, window, cx| close(event, window, cx))
            }))
            .g_enter(self.key, GMotion::rise(8.).on_spring(motion::SPRING), cx)
    }
}

#[derive(IntoElement)]
pub struct GComposerHint {
    icon: &'static str,
    text: SharedString,
    color: Option<Hsla>,
    strong: bool,
    rises: bool,
}

impl GComposerHint {
    pub fn new(icon: &'static str, text: impl Into<SharedString>) -> Self {
        GComposerHint {
            icon,
            text: text.into(),
            color: None,
            strong: false,
            rises: false,
        }
    }

    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }

    pub fn strong(mut self, strong: bool) -> Self {
        self.strong = strong;
        self
    }

    pub fn rises(mut self) -> Self {
        self.rises = true;
        self
    }
}

impl RenderOnce for GComposerHint {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = self.color.unwrap_or(cx.theme().colors.text_discret);
        let line = glass::panel(GMaterial::liquid(), 10., cx)
            .flex()
            .items_center()
            .gap(px(if self.rises { 6. } else { 4. }))
            .px(px(10.))
            .py(px(4.))
            .g_text(text::CAPTION)
            .when(self.strong, |line| line.font_weight(FontWeight::SEMIBOLD))
            .text_color(color)
            .child(icon(
                self.icon,
                px(if self.rises { 12. } else { 11. }),
                color,
            ))
            .child(self.text.clone());
        let line = div().flex().mx(px(14.)).mb(px(6.)).child(line);
        if self.rises {
            line.g_enter(
                SharedString::from(format!("g-hint-{}", self.text)),
                GMotion::rise(4.),
                cx,
            )
            .into_any_element()
        } else {
            line.into_any_element()
        }
    }
}
