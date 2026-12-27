use crate::glass::{self, GMaterial};
use crate::hover::GHoverBox as _;
use crate::text_field::{GFieldFrame, GTextInput};
use crate::theme::{ActiveTheme, alpha};
use crate::tokens::text;
use crate::zoom::GScaledText;
use gpui::{
    AnyElement, App, Entity, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window,
    div, px,
};

#[derive(IntoElement)]
pub struct GAssistantHeader {
    name: SharedString,
    status: SharedString,
    portrait: Option<AnyElement>,
    scale: f32,
    children: Vec<AnyElement>,
}

impl GAssistantHeader {
    pub fn new(name: impl Into<SharedString>, status: impl Into<SharedString>) -> Self {
        GAssistantHeader {
            name: name.into(),
            status: status.into(),
            portrait: None,
            scale: 1.,
            children: Vec::new(),
        }
    }

    pub fn portrait(mut self, portrait: impl IntoElement) -> Self {
        self.portrait = Some(portrait.into_any_element());
        self
    }

    pub fn scale(mut self, scale: f32) -> Self {
        self.scale = scale;
        self
    }
}

impl ParentElement for GAssistantHeader {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for GAssistantHeader {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let frame = cx.theme().bars;
        let scale = self.scale;
        let k = |points: f32| px(points * scale);
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(k(10.))
            .h(k(52.))
            .pl(k(12.))
            .pr(k(14.))
            .children(self.portrait.map(|portrait| {
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .size(k(32.))
                    .rounded_full()
                    .bg(alpha(frame.text, 0.06))
                    .child(portrait)
            }))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .g_text_at(scale, text::HEADLINE)
                            .text_color(frame.text)
                            .child(self.name),
                    )
                    .child(
                        div()
                            .g_text_at(scale, text::CAPTION)
                            .text_color(frame.text_discret)
                            .truncate()
                            .child(self.status),
                    ),
            )
            .children(self.children)
    }
}

#[derive(IntoElement)]
pub struct GAssistantComposer {
    field: Entity<GTextInput>,
    placeholder: SharedString,
    scale: f32,
    settled: bool,
    children: Vec<AnyElement>,
}

impl GAssistantComposer {
    pub fn new(field: Entity<GTextInput>, placeholder: impl Into<SharedString>) -> Self {
        GAssistantComposer {
            field,
            placeholder: placeholder.into(),
            scale: 1.,
            settled: true,
            children: Vec::new(),
        }
    }

    pub fn scale(mut self, scale: f32, settled: bool) -> Self {
        self.scale = scale;
        self.settled = settled;
        self
    }
}

impl ParentElement for GAssistantComposer {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for GAssistantComposer {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let scale = self.scale;
        let k = |points: f32| px(points * scale);
        let field = if self.settled {
            GFieldFrame::new(self.field.clone())
                .bare()
                .into_any_element()
        } else {
            let written = self.field.read(cx).text().to_owned();
            let (shown, color) = if written.is_empty() {
                (self.placeholder, colors.text_discret)
            } else {
                (written.into(), colors.text_primary)
            };
            div()
                .w_full()
                .g_text_at(scale, text::BODY)
                .text_color(color)
                .truncate()
                .child(shown)
                .into_any_element()
        };
        div()
            .relative()
            .flex()
            .items_center()
            .gap(k(6.))
            .pl(k(16.))
            .pr(k(6.))
            .py(k(5.))
            .rounded_full()
            .child(glass::glass_layer(GMaterial::hollow(), k(22.)))
            .hovered_box(k(22.), cx)
            .focuses(&self.field, cx)
            .child(div().flex_1().min_w_0().py(k(4.)).child(field))
            .children(self.children)
    }
}
