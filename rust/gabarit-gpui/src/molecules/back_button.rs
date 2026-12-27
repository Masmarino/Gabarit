use std::rc::Rc;

use gpui::{
    App, ClickEvent, ElementId, IntoElement, ParentElement, RenderOnce, Role, SharedString, Styled,
    Window, div, prelude::*, px,
};

use crate::assets::icon;
use crate::button::ClickHandler;
use crate::hover::GHover;
use crate::keyboard::GReachable;
use crate::theme::{ActiveTheme, GTextExt};
use crate::tokens::{radius, text};

#[derive(IntoElement)]
pub struct GBackButton {
    id: ElementId,
    label: SharedString,
    said: Option<SharedString>,
    click: Option<ClickHandler>,
}

impl GBackButton {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        GBackButton {
            id: id.into(),
            label: label.into(),
            said: None,
            click: None,
        }
    }

    pub fn said(mut self, said: impl Into<SharedString>) -> Self {
        self.said = Some(said.into());
        self
    }

    pub fn on_click(
        mut self,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.click = Some(Rc::new(click));
        self
    }
}

impl RenderOnce for GBackButton {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let bars = cx.theme().bars;
        div()
            .id(self.id)
            .role(Role::Button)
            .aria_label(self.said.unwrap_or_else(|| self.label.clone()))
            .reachable(cx)
            .flex()
            .items_center()
            .gap(px(4.))
            .px(px(8.))
            .h(px(28.))
            .rounded(px(radius::SM))
            .hover_veil_of(bars.hover)
            .cursor_pointer()
            .when_some(self.click, |button, click| {
                button.on_click(move |event, window, cx| click(event, window, cx))
            })
            .child(icon("caret-left", px(14.), bars.text_secondary))
            .child(
                div()
                    .g_text(text::CALLOUT)
                    .text_color(bars.text_secondary)
                    .child(self.label),
            )
    }
}
