use crate::disc::GDisc;
use crate::menu::menu_shadow;
use crate::theme::{ActiveTheme, alpha, mix, white};
use gpui::{
    App, Div, ElementId, FontWeight, ParentElement, Role, SharedString, Stateful, Styled, div,
    prelude::*, px,
};

pub fn fan_disc(pointed: bool, cx: &App) -> Div {
    let colors = cx.theme().colors;
    let dark = cx.theme().is_dark();
    let edge = match (pointed, dark) {
        (true, _) => alpha(colors.accent, 0.55),
        (false, true) => white(0.10),
        (false, false) => alpha(colors.hairline, 0.9),
    };
    div()
        .rounded_full()
        .bg(if dark {
            mix(colors.surface, white(1.0), 0.06)
        } else {
            colors.surface
        })
        .border_1()
        .border_color(edge)
        .shadow(menu_shadow(dark))
}

pub fn fan_place(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    size: f32,
) -> Stateful<Div> {
    div()
        .id(id)
        .role(Role::Button)
        .aria_label(label)
        .size(px(size))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
}

pub fn fan_key(number: usize, cx: &App) -> GDisc {
    let colors = cx.theme().colors;
    GDisc::new(15.)
        .color(colors.accent)
        .text_size(px(9.5))
        .font_weight(FontWeight::BOLD)
        .text_color(colors.on_primary)
        .child(number.to_string())
}

pub fn fan_root(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    size: f32,
    open: bool,
    cx: &App,
) -> Stateful<Div> {
    let shine = if cx.theme().is_dark() { 0.22 } else { 0.12 };
    fan_place(id, label, size)
        .rounded_full()
        .aria_expanded(open)
        .when(open, |root| root.bg(alpha(cx.theme().colors.accent, shine)))
}
