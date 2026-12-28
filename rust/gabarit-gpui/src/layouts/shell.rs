use gpui::{AnyElement, Corners, Div, IntoElement, ParentElement, Pixels, Styled, div, px};

use crate::ground::window_ground;

/// The page sits under the band, `height` tall; one that scrolls may go up beneath it (`scroll::under_band`).
pub fn shell<E: Styled + ParentElement>(
    root: E,
    rail: impl IntoElement,
    (band, height): (impl IntoElement, f32),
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
                .relative()
                .flex_1()
                .min_w_0()
                .h_full()
                .rounded_br(corners.bottom_right)
                .overflow_hidden()
                .child(
                    div()
                        .absolute()
                        .top(px(height))
                        .left_0()
                        .right_0()
                        .bottom_0()
                        .child(page)
                        .children(over),
                )
                .child(div().absolute().top_0().left_0().right_0().child(band)),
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
