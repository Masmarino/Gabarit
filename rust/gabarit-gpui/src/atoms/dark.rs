use gpui::{
    BoxShadow, Div, ElementId, Hsla, InteractiveElement, ParentElement, Role, SharedString,
    Stateful, StatefulInteractiveElement, Styled, div, px,
};

use crate::assets::icon;
use crate::hover::GHover;
use crate::keyboard::{self, GReachable};
use crate::theme::{GColors, alpha, black, hsla, mix, white};
use crate::tokens::DARK;

pub fn colors() -> GColors {
    DARK.map(hsla)
}

pub fn focus_ring() -> Vec<BoxShadow> {
    keyboard::focus_ring_of(hsla(DARK.accent))
}

pub(crate) fn lit_surface() -> Hsla {
    mix(hsla(DARK.surface), hsla(DARK.text_primary), 0.14)
}

pub fn surface(radius: f32) -> Div {
    div()
        .rounded(px(radius))
        .bg(hsla(DARK.surface))
        .border_1()
        .border_color(hsla(DARK.hairline))
}

pub fn field(radius: f32, focused: bool) -> Div {
    let field = surface(radius).flex().items_center();
    if focused {
        field.shadow(vec![
            BoxShadow::new(px(0.), px(0.), alpha(hsla(DARK.accent), 0.18)).blur_radius(px(12.)),
        ])
    } else {
        field
    }
}

pub fn card(radius: f32) -> Div {
    let radius = radius.min(12.);
    let inner = |element: Div| {
        element
            .absolute()
            .top(px(1.))
            .left(px(1.))
            .right(px(1.))
            .bottom(px(1.))
            .rounded(px(radius - 1.))
    };
    surface(radius)
        .relative()
        .shadow(vec![
            BoxShadow::new(px(0.), px(2.), hsla(DARK.card_shadow)).blur_radius(px(6.)),
        ])
        .child(
            inner(div())
                .border_t_1()
                .border_color(hsla(DARK.relief_highlight)),
        )
        .child(
            inner(div())
                .border_b_1()
                .border_color(hsla(DARK.relief_shade)),
        )
}

fn named(element: Div, id: ElementId, label: SharedString) -> Stateful<Div> {
    element
        .id(id)
        .role(Role::Button)
        .aria_label(label)
        .reachable_with(focus_ring())
        .cursor_pointer()
}

pub fn card_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    radius: f32,
) -> Stateful<Div> {
    named(card(radius), id.into(), label.into()).hover_veil_of(lit_surface())
}

pub fn pill(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    height: f32,
) -> Stateful<Div> {
    named(surface(height / 2.), id.into(), label.into())
        .h(px(height))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .hover_veil_of(lit_surface())
}

pub fn chip(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    radius: f32,
) -> Stateful<Div> {
    named(surface(radius), id.into(), label.into()).hover_veil_of(hsla(DARK.hover))
}

pub fn bare(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Stateful<Div> {
    named(div(), id.into(), label.into()).hover_dim()
}

pub fn still(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Stateful<Div> {
    named(div(), id.into(), label.into())
}

pub fn row(id: impl Into<ElementId>, label: impl Into<SharedString>, radius: f32) -> Stateful<Div> {
    named(div().rounded(px(radius)), id.into(), label.into()).hover_veil_of(hsla(DARK.hover))
}

pub fn filled(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    radius: f32,
    ground: impl Into<Hsla>,
) -> Stateful<Div> {
    bare(id, label).rounded(px(radius)).bg(ground.into())
}

pub fn own_bubble() -> Div {
    div()
        .rounded(px(12.))
        .rounded_br(px(4.))
        .bg(hsla(DARK.primary))
        .text_color(hsla(DARK.on_primary))
}

pub fn corner_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    symbol: &'static str,
    group: impl Into<SharedString>,
) -> Stateful<Div> {
    filled(id, label, 9., black(0.6))
        .absolute()
        .top(px(5.))
        .right(px(5.))
        .size(px(18.))
        .border_1()
        .border_color(white(0.2))
        .flex()
        .items_center()
        .justify_center()
        .invisible()
        .group_hover(group, Styled::visible)
        .child(icon(symbol, px(8.), hsla(DARK.text_primary)))
}
