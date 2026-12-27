use gpui::{
    App, Div, ElementId, Hsla, InteractiveElement, ParentElement, Role, SharedString, Stateful,
    StatefulInteractiveElement, Styled, div, px,
};

use crate::glass::{GMaterial, glass_layer};
use crate::hover::GHover;
use crate::keyboard::GReachable;
use crate::theme::{ActiveTheme, alpha};
use crate::tokens::radius;

pub fn bare(id: impl Into<ElementId>, label: impl Into<SharedString>, cx: &App) -> Stateful<Div> {
    div()
        .id(id)
        .role(Role::Button)
        .aria_label(label)
        .reachable(cx)
        .cursor_pointer()
        .hover_dim()
}

pub fn row(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    radius: f32,
    chosen: bool,
    cx: &App,
) -> Stateful<Div> {
    let colors = cx.theme().colors;
    tinted_row(
        id,
        label,
        radius,
        chosen.then_some(colors.selected_fill),
        colors.row_hover,
        cx,
    )
}

pub fn tinted_row(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    radius: f32,
    ground: Option<Hsla>,
    veil: Hsla,
    cx: &App,
) -> Stateful<Div> {
    let row = div()
        .id(id)
        .role(Role::Button)
        .aria_label(label)
        .reachable(cx)
        .rounded(px(radius))
        .cursor_pointer();
    match ground {
        Some(ground) => row.bg(ground),
        None => row.hover_veil_of(veil),
    }
}

pub fn filled(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    radius: f32,
    ground: impl Into<Hsla>,
    cx: &App,
) -> Stateful<Div> {
    bare(id, label, cx).rounded(px(radius)).bg(ground.into())
}

pub fn still(id: impl Into<ElementId>, label: impl Into<SharedString>, cx: &App) -> Stateful<Div> {
    div()
        .id(id)
        .role(Role::Button)
        .aria_label(label)
        .reachable(cx)
        .cursor_pointer()
}

pub fn wide(id: impl Into<ElementId>, label: impl Into<SharedString>, cx: &App) -> Stateful<Div> {
    still(id, label, cx).hover_wide(cx)
}

pub fn quiet(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    edged: bool,
    cx: &App,
) -> Stateful<Div> {
    let colors = cx.theme().colors;
    let capsule = still(id, label, cx)
        .flex()
        .items_center()
        .rounded_full()
        .text_color(colors.text_secondary)
        .hover(move |style| {
            style
                .text_color(colors.text_primary)
                .bg(alpha(colors.accent, 0.08))
        });
    if edged {
        capsule.border_1().border_color(alpha(colors.accent, 0.22))
    } else {
        capsule
    }
}

pub fn trigger(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    radius: f32,
    cx: &App,
) -> Stateful<Div> {
    let veil = alpha(cx.theme().colors.text_primary, 0.06);
    tinted_trigger(id, label, radius, veil).justify_center()
}

pub fn tinted_trigger(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    radius: f32,
    veil: Hsla,
) -> Stateful<Div> {
    div()
        .id(id)
        .role(Role::Button)
        .aria_label(label)
        .flex()
        .items_center()
        .rounded(px(radius))
        .cursor_pointer()
        .hover_veil_of(veil)
}

pub fn glass(id: impl Into<ElementId>, label: impl Into<SharedString>, cx: &App) -> Stateful<Div> {
    tinted_row(id, label, 6., None, cx.theme().colors.hover, cx)
        .relative()
        .flex()
        .items_center()
        .child(glass_layer(GMaterial::liquid_thin(), px(radius::PILL)))
}
