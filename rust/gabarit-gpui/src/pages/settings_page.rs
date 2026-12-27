use gpui::{
    AnyElement, App, Corners, IntoElement, ParentElement, Pixels, SharedString, Styled, div,
};

use crate::ground::window_ground;
use crate::motion::{GMotion, GMotionExt};

#[allow(clippy::too_many_arguments)]
pub fn settings_page<E: Styled + ParentElement>(
    root: E,
    header: impl IntoElement,
    column: impl IntoElement,
    section: impl Into<SharedString>,
    page: impl IntoElement,
    over: impl IntoIterator<Item = AnyElement>,
    corners: Corners<Pixels>,
    cx: &App,
) -> E {
    root.relative()
        .flex()
        .flex_col()
        .size_full()
        .child(window_ground(corners))
        .child(header)
        .child(div().flex().flex_1().min_h_0().child(column).child(
            div().flex_1().min_w_0().h_full().child(page).g_enter(
                section.into(),
                GMotion::rise(8.),
                cx,
            ),
        ))
        .children(over)
}
