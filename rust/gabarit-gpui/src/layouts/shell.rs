use gpui::{AnyElement, Corners, Div, IntoElement, ParentElement, Pixels, Styled, div, px};

use crate::ground::window_ground;

pub fn shell<E: Styled + ParentElement>(
    root: E,
    rail: impl IntoElement,
    band: impl IntoElement,
    page: impl IntoElement,
    over: impl IntoIterator<Item = AnyElement>,
    corners: Corners<Pixels>,
) -> E {
    root.relative()
        .flex()
        .size_full()
        .child(window_ground(corners))
        .child(rail)
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .h_full()
                .child(band)
                .child(
                    div()
                        .relative()
                        .flex_1()
                        .min_h_0()
                        .rounded_br(corners.bottom_right)
                        .overflow_hidden()
                        .child(page)
                        .children(over),
                ),
        )
}

pub fn over_page(element: impl IntoElement) -> Div {
    div()
        .absolute()
        .top(px(0.))
        .left(px(0.))
        .size_full()
        .child(element)
}

pub fn centered(element: impl IntoElement) -> Div {
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .child(element)
}
