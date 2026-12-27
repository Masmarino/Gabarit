use std::rc::Rc;

use gpui::{
    App, ClickEvent, FontWeight, Hsla, IntoElement, ParentElement, RenderOnce, Role, SharedString,
    Styled, Toggled, Window, div, prelude::*, px,
};

use crate::assets::icon;
use crate::atoms::dot::GDot;
use crate::button::ClickHandler;
use crate::hover::GHover;
use crate::keyboard::GReachable;
use crate::theme::{ActiveTheme, GTextExt, alpha};
use crate::tokens::{GTextStyle, text};
use crate::zoom::GScaledText;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GChipStyle {
    #[default]
    Plain,
    Tinted,
    Filled,
    Outlined,
}

#[derive(IntoElement)]
pub struct GChip {
    id: SharedString,
    label: SharedString,
    name: Option<SharedString>,
    icon: Option<SharedString>,
    dot: Option<Hsla>,
    style: GChipStyle,
    tint: Option<Hsla>,
    ink: Option<Hsla>,
    ground: Option<Hsla>,
    selected: Option<bool>,
    role: Role,
    text: Option<GTextStyle>,
    small: bool,
    scale: f32,
    click: Option<ClickHandler>,
    remove: Option<(SharedString, ClickHandler)>,
}

impl GChip {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        GChip {
            id: id.into(),
            label: label.into(),
            name: None,
            icon: None,
            dot: None,
            style: GChipStyle::Plain,
            tint: None,
            ink: None,
            ground: None,
            selected: None,
            role: Role::Button,
            text: None,
            small: false,
            scale: 1.,
            click: None,
            remove: None,
        }
    }

    pub fn style(mut self, style: GChipStyle) -> Self {
        self.style = style;
        self
    }

    pub fn name(mut self, name: impl Into<SharedString>) -> Self {
        self.name = Some(name.into());
        self
    }

    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn dot(mut self, color: impl Into<Hsla>) -> Self {
        self.dot = Some(color.into());
        self
    }

    pub fn tint(mut self, tint: impl Into<Hsla>) -> Self {
        self.tint = Some(tint.into());
        self
    }

    pub fn ink(mut self, ink: impl Into<Hsla>) -> Self {
        self.ink = Some(ink.into());
        self
    }

    pub fn ground(mut self, ground: impl Into<Hsla>) -> Self {
        self.ground = Some(ground.into());
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = Some(selected);
        self.role = Role::RadioButton;
        self
    }

    pub fn role(mut self, role: Role) -> Self {
        self.role = role;
        self
    }

    pub fn text_style(mut self, style: GTextStyle) -> Self {
        self.text = Some(style);
        self
    }

    pub fn small(mut self) -> Self {
        self.small = true;
        self
    }

    pub fn scale(mut self, scale: f32) -> Self {
        self.scale = scale;
        self
    }

    pub fn on_click(
        mut self,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.click = Some(Rc::new(click));
        self
    }

    pub fn on_remove(
        mut self,
        name: impl Into<SharedString>,
        remove: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.remove = Some((name.into(), Rc::new(remove)));
        self
    }
}

impl RenderOnce for GChip {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let k = |length: f32| px(length * self.scale);
        let on = self.selected.unwrap_or(false);
        let tint = self.tint.unwrap_or(colors.accent);
        let tinted_ink = self.tint.unwrap_or(colors.accent_text);
        let (ground, ink) = match self.style {
            GChipStyle::Plain if on => (alpha(tint, 0.16), tinted_ink),
            GChipStyle::Plain => (alpha(colors.text_primary, 0.06), colors.text_secondary),
            GChipStyle::Tinted | GChipStyle::Outlined => (alpha(tint, 0.14), tinted_ink),
            GChipStyle::Filled if on => (tint, colors.on_primary),
            GChipStyle::Filled => (colors.track, colors.ink_2),
        };
        let ink = self.ink.unwrap_or(ink);
        let ground = self.ground.unwrap_or(ground);
        let style = self.text.unwrap_or(text::CAPTION);
        let icon_size = style.desktop;
        let (side, over) = if self.small { (7., 1.) } else { (10., 3.) };
        let choosable = self.selected.is_some();
        div()
            .id(self.id)
            .flex()
            .flex_none()
            .items_center()
            .gap(k(5.))
            .px(k(side))
            .py(k(over))
            .rounded_full()
            .bg(ground)
            .when(self.style == GChipStyle::Outlined, |chip| {
                chip.border_1().border_color(alpha(tint, 0.3))
            })
            .map(|chip| {
                if self.scale == 1. {
                    chip.g_text(style)
                } else {
                    chip.g_text_at(self.scale, style)
                }
            })
            .font_weight(FontWeight::MEDIUM)
            .text_color(ink)
            .when_some(self.click, |chip, click| {
                chip.role(self.role)
                    .aria_label(self.name.unwrap_or_else(|| self.label.clone()))
                    .when(choosable, |chip| {
                        chip.aria_toggled(if on { Toggled::True } else { Toggled::False })
                    })
                    .reachable(cx)
                    .cursor_pointer()
                    .map(|chip| {
                        if choosable {
                            chip.hover_veil_of(if on { ground } else { alpha(tint, 0.10) })
                        } else {
                            chip.hover_dim()
                        }
                    })
                    .on_click(move |event, window, cx| click(event, window, cx))
            })
            .children(
                self.dot
                    .map(|color| GDot::new().size(8. * self.scale).color(color)),
            )
            .children(self.icon.map(|name| icon(&name, k(icon_size), ink)))
            .child(self.label)
            .children(self.remove.map(|(name, remove)| {
                div()
                    .id("g-chip-remove")
                    .role(Role::Button)
                    .aria_label(name)
                    .reachable(cx)
                    .cursor_pointer()
                    .hover_dim()
                    .on_click(move |event, window, cx| {
                        cx.stop_propagation();
                        remove(event, window, cx);
                    })
                    .child(icon("x", k(icon_size - 1.), ink))
            }))
    }
}
