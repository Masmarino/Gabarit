use gpui::{App, Div, ElementId, Stateful, div, prelude::*, px};

use crate::window::page_corner;

pub fn scroll_area(id: impl Into<ElementId>) -> Stateful<Div> {
    div()
        .id(id)
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .restrict_scroll_to_axis()
}

pub fn scroll_page(id: impl Into<ElementId>, cx: &App) -> Stateful<Div> {
    held_page(id, cx)
        .overflow_y_scroll()
        .restrict_scroll_to_axis()
}

pub fn held_page(id: impl Into<ElementId>, cx: &App) -> Stateful<Div> {
    div()
        .id(id)
        .size_full()
        .flex_1()
        .min_w_0()
        .rounded_br(page_corner(cx))
}

pub fn side_column(id: impl Into<ElementId>, width: f32) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .flex_col()
        .gap(px(2.))
        .w(px(width))
        .flex_none()
        .h_full()
        .overflow_y_scroll()
        .restrict_scroll_to_axis()
}

pub fn page_column(width: f32, margin: f32, top: f32, content: impl IntoElement) -> Div {
    div()
        .w_full()
        .flex()
        .justify_center()
        .px(px(margin))
        .pt(px(top))
        .pb(px(48.))
        .child(div().w_full().max_w(px(width)).child(content))
}

/// A page that scrolls beneath the band above it, `height` tall; `page` leaves that much above its content.
pub fn under_band(height: f32, page: impl IntoElement) -> Div {
    div().relative().size_full().flex_1().min_w_0().child(
        div()
            .absolute()
            .top(px(-height))
            .left_0()
            .right_0()
            .bottom_0()
            .child(page),
    )
}
