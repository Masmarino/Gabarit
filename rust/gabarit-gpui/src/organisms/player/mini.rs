use crate::artwork::GArtwork;
use crate::button::ClickHandler;
use crate::glass::{self, GMaterial};
use crate::hover::GHover;
use crate::keyboard::GReachable;
use crate::media_button::GMediaButton;
use crate::theme::{ActiveTheme, GTextExt, white};
use crate::tokens::{radius, text};
use gpui::{
    AnyElement, App, ClickEvent, ElementId, FontWeight, Hsla, IntoElement, ParentElement,
    RenderOnce, Role, SharedString, Styled, Window, div, prelude::*, px,
};
use std::rc::Rc;

pub fn transport(
    id: impl Into<ElementId>,
    icon: &'static str,
    label: impl Into<SharedString>,
    icon_size: f32,
    side: f32,
    ink: impl Into<Hsla>,
) -> GMediaButton {
    GMediaButton::new(id, icon, label)
        .size(side, icon_size)
        .ink(ink)
        .hover(white(0.12))
        .silent()
}

#[derive(IntoElement)]
pub struct GMiniPlayer {
    id: ElementId,
    title: SharedString,
    subtitle: SharedString,
    said: Option<SharedString>,
    artwork: GArtwork,
    controls: Vec<AnyElement>,
    click: Option<ClickHandler>,
}

impl GMiniPlayer {
    pub fn new(
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        subtitle: impl Into<SharedString>,
        artwork: GArtwork,
    ) -> Self {
        GMiniPlayer {
            id: id.into(),
            title: title.into(),
            subtitle: subtitle.into(),
            said: None,
            artwork,
            controls: Vec::new(),
            click: None,
        }
    }

    pub fn said(mut self, said: impl Into<SharedString>) -> Self {
        self.said = Some(said.into());
        self
    }

    pub fn control(mut self, control: impl IntoElement) -> Self {
        self.controls.push(control.into_any_element());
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

impl RenderOnce for GMiniPlayer {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        glass::panel(GMaterial::liquid(), radius::GLASS, cx)
            .id(self.id)
            .role(Role::Button)
            .aria_label(self.said.unwrap_or_else(|| self.title.clone()))
            .reachable(cx)
            .flex()
            .flex_none()
            .items_center()
            .gap(px(10.))
            .mx(px(16.))
            .mb(px(14.))
            .h(px(54.))
            .px(px(12.))
            .hover_ring(cx)
            .cursor_pointer()
            .when_some(self.click, |bar, click| {
                bar.on_click(move |event, window, cx| click(event, window, cx))
            })
            .child(self.artwork)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .g_text(text::SUBHEADLINE)
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(colors.text_primary)
                            .truncate()
                            .child(self.title),
                    )
                    .child(
                        div()
                            .g_text(text::CAPTION)
                            .text_color(colors.text_secondary)
                            .truncate()
                            .child(self.subtitle),
                    ),
            )
            .children(self.controls)
    }
}
