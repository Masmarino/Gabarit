use crate::assets::icon;
use crate::stage;
use crate::theme::GTextExt;
use crate::tokens::text;
use gpui::{
    AnyElement, App, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div, px,
};

#[derive(IntoElement)]
pub struct GCallBar {
    radius: f32,
    children: Vec<AnyElement>,
}

impl GCallBar {
    pub fn new(radius: f32) -> Self {
        GCallBar {
            radius,
            children: Vec::new(),
        }
    }
}

impl ParentElement for GCallBar {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for GCallBar {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .justify_center()
            .gap(px(12.))
            .py(px(14.))
            .bg(stage::bar())
            .rounded_b(px(self.radius))
            .border_t_1()
            .border_color(stage::edge())
            .children(self.children)
    }
}

#[derive(IntoElement)]
pub struct GCallStatus {
    icon: &'static str,
    label: SharedString,
    live: bool,
    trailing: Option<SharedString>,
}

impl GCallStatus {
    pub fn new(icon: &'static str, label: impl Into<SharedString>, live: bool) -> Self {
        GCallStatus {
            icon,
            label: label.into(),
            live,
            trailing: None,
        }
    }

    pub fn trailing(mut self, trailing: impl Into<SharedString>) -> Self {
        self.trailing = Some(trailing.into());
        self
    }
}

impl RenderOnce for GCallStatus {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let ink = if self.live {
            stage::live()
        } else {
            stage::ink_3()
        };
        div()
            .flex()
            .items_center()
            .gap(px(8.))
            .px(px(16.))
            .py(px(10.))
            .g_text(text::CAPTION)
            .text_color(ink)
            .child(icon(self.icon, px(13.), ink))
            .child(self.label)
            .child(div().flex_1())
            .children(self.trailing)
    }
}
