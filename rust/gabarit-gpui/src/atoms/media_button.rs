use std::rc::Rc;

use gpui::{
    App, ClickEvent, ElementId, Hsla, IntoElement, ParentElement, RenderOnce, Role, SharedString,
    Styled, Toggled, Window, div, prelude::*, px,
};

use crate::assets::icon;
use crate::button::ClickHandler;
use crate::hover::GHover;
use crate::keyboard::{self, GReachable};
use crate::theme::ActiveTheme;
use crate::tooltip::GTooltip;

#[derive(IntoElement)]
pub struct GMediaButton {
    id: ElementId,
    icon: &'static str,
    label: SharedString,
    size: f32,
    icon_size: f32,
    radius: Option<f32>,
    wide: bool,
    ground: Option<Hsla>,
    ink: Option<Hsla>,
    hover: Option<Hsla>,
    toggled: Option<bool>,
    disabled: bool,
    on_dark: bool,
    silent: bool,
    hint: Option<SharedString>,
    click: Option<ClickHandler>,
}

impl GMediaButton {
    pub fn new(
        id: impl Into<ElementId>,
        icon: &'static str,
        label: impl Into<SharedString>,
    ) -> Self {
        GMediaButton {
            id: id.into(),
            icon,
            label: label.into(),
            size: 36.,
            icon_size: 15.,
            radius: None,
            wide: false,
            ground: None,
            ink: None,
            hover: None,
            toggled: None,
            disabled: false,
            on_dark: false,
            silent: false,
            hint: None,
            click: None,
        }
    }

    pub fn size(mut self, size: f32, icon_size: f32) -> Self {
        self.size = size;
        self.icon_size = icon_size;
        self
    }

    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(radius);
        self
    }

    pub fn wide(mut self) -> Self {
        self.wide = true;
        self
    }

    pub fn colors(mut self, ground: impl Into<Hsla>, ink: impl Into<Hsla>) -> Self {
        self.ground = Some(ground.into());
        self.ink = Some(ink.into());
        self
    }

    pub fn ink(mut self, ink: impl Into<Hsla>) -> Self {
        self.ink = Some(ink.into());
        self
    }

    pub fn hover(mut self, hover: impl Into<Hsla>) -> Self {
        self.hover = Some(hover.into());
        self
    }

    pub fn toggled(mut self, on: bool) -> Self {
        self.toggled = Some(on);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_dark(mut self) -> Self {
        self.on_dark = true;
        self
    }

    pub fn hint(mut self, hint: impl Into<SharedString>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    pub fn silent(mut self) -> Self {
        self.silent = true;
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

impl RenderOnce for GMediaButton {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let ink = self.ink.unwrap_or(colors.text_primary);
        let enabled = !self.disabled;
        let ring = if self.on_dark {
            keyboard::focus_ring_on_dark()
        } else {
            keyboard::focus_ring(cx)
        };
        let label = self.hint.unwrap_or_else(|| self.label.clone());
        div()
            .id(self.id)
            .role(if self.toggled.is_some() {
                Role::Switch
            } else {
                Role::Button
            })
            .aria_label(self.label)
            .when_some(self.toggled, |button, on| {
                button.aria_toggled(if on { Toggled::True } else { Toggled::False })
            })
            .flex()
            .items_center()
            .justify_center()
            .map(|button| {
                if self.wide {
                    button.flex_1().h(px(self.size))
                } else {
                    button.flex_none().size(px(self.size))
                }
            })
            .map(|button| match self.radius {
                Some(radius) => button.rounded(px(radius)),
                None => button.rounded_full(),
            })
            .when_some(self.ground, |button, ground| button.bg(ground))
            .when(enabled, |button| {
                button
                    .reachable_with(ring)
                    .cursor_pointer()
                    .map(|button| match (self.hover, self.ground) {
                        (Some(hover), _) => button.hover_veil_of(hover),
                        (None, Some(_)) => button.hover_dim(),
                        (None, None) => button.hover_veil_of(colors.row_hover),
                    })
                    .active(|style| style.opacity(0.6))
                    .when_some(self.click, |button, click| {
                        button.on_click(move |event, window, cx| {
                            cx.stop_propagation();
                            click(event, window, cx);
                        })
                    })
            })
            .when(!enabled, |button| button.opacity(0.4))
            .when(!self.silent, |button| {
                button.tooltip(move |_, cx| cx.new(|_| GTooltip::new(label.clone())).into())
            })
            .child(icon(self.icon, px(self.icon_size), ink))
    }
}
