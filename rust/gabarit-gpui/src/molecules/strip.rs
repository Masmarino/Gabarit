use gpui::{
    App, Div, ElementId, InteractiveElement, Role, SharedString, Stateful, Styled, div, prelude::*,
};

use crate::corners::{self, GCorners};
use crate::form_rows::row_hover_fill;
use crate::hover::GHover;
use crate::keyboard::GReachable;
use crate::theme::ActiveTheme;

pub fn strip_above(cx: &App) -> Div {
    div()
        .flex()
        .items_center()
        .border_b_1()
        .border_color(cx.theme().colors.hairline)
}

pub fn parted(parted: bool, cx: &App) -> Div {
    let hairline = cx.theme().colors.hairline;
    div().when(parted, |line| line.border_t_1().border_color(hairline))
}

pub fn card_line(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    index: usize,
    count: usize,
    radius: f32,
    cx: &App,
) -> Stateful<Div> {
    parted(index > 0, cx)
        .id(id)
        .role(Role::Button)
        .aria_label(label)
        .reachable(cx)
        .corners(corners::in_column(
            index,
            count,
            corners::inside(radius, 1.),
        ))
        .cursor_pointer()
        .hover_veil_of(row_hover_fill(cx))
}

pub fn side_list(cx: &App) -> Div {
    div()
        .flex()
        .flex_col()
        .border_r_1()
        .border_color(cx.theme().colors.hairline)
}
