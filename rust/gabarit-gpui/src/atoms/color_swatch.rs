use std::rc::Rc;

use gpui::{
    App, ClickEvent, Hsla, IntoElement, ParentElement, RenderOnce, Role, SharedString, Styled,
    Toggled, Window, div, prelude::*, px, transparent_black, white,
};

use crate::assets::icon;
use crate::button::ClickHandler;
use crate::hover::GHover;
use crate::keyboard::GReachable;
use crate::theme::{ActiveTheme, alpha};

#[derive(IntoElement)]
pub struct GColorSwatch {
    id: SharedString,
    name: SharedString,
    color: Option<Hsla>,
    size: f32,
    selected: bool,
    tight: bool,
    ring: Option<Hsla>,
    check: bool,
    click: Option<ClickHandler>,
}

impl GColorSwatch {
    pub fn new(
        id: impl Into<SharedString>,
        name: impl Into<SharedString>,
        color: Option<Hsla>,
    ) -> Self {
        GColorSwatch {
            id: id.into(),
            name: name.into(),
            color,
            size: 16.,
            selected: false,
            tight: false,
            ring: None,
            check: false,
            click: None,
        }
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn tight(mut self) -> Self {
        self.tight = true;
        self
    }

    pub fn ring(mut self, color: impl Into<Hsla>) -> Self {
        self.ring = Some(color.into());
        self
    }

    pub fn check(mut self) -> Self {
        self.check = true;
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

impl RenderOnce for GColorSwatch {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let size = px(self.size);
        div()
            .id(self.id)
            .role(Role::RadioButton)
            .aria_label(self.name)
            .aria_toggled(if self.selected {
                Toggled::True
            } else {
                Toggled::False
            })
            .reachable(cx)
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(if self.tight { size } else { size + px(6.) })
            .rounded_full()
            .border_2()
            .border_color(match (self.selected, self.tight) {
                (true, _) => self.ring.unwrap_or(colors.accent),
                (false, true) => transparent_black(),
                (false, false) => alpha(colors.accent, 0.),
            })
            .cursor_pointer()
            .when(self.tight, |swatch| swatch.hover_ring(cx))
            .when_some(self.click, |swatch, click| {
                swatch.on_click(move |event, window, cx| click(event, window, cx))
            })
            .map(|swatch| match self.color {
                Some(color) if self.tight => {
                    swatch
                        .bg(color)
                        .when(self.check && self.selected, |swatch| {
                            swatch.child(icon(
                                "check",
                                px(if size < px(24.) { 12. } else { 14. }),
                                white(),
                            ))
                        })
                }
                Some(color) => swatch.child(div().size(size).rounded_full().bg(color)),
                None => swatch.child(
                    div()
                        .size(size)
                        .rounded_full()
                        .border_1()
                        .border_color(colors.border)
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(icon("prohibit", size * 0.7, colors.text_discret)),
                ),
            })
    }
}
