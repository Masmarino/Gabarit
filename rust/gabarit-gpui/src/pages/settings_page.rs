use gpui::{
    AnyElement, App, Corners, IntoElement, ParentElement, Pixels, SharedString, Styled, div, px,
};

use crate::ground::window_ground;
use crate::motion::{GMotion, GMotionExt};
use crate::window_header::HEADER_HEIGHT;

/// The page scrolls under the header: it leaves `HEADER_HEIGHT` above its content.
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
        .size_full()
        .child(window_ground(corners))
        .child(
            div()
                .flex()
                .size_full()
                .child(
                    div()
                        .flex_none()
                        .h_full()
                        .pt(px(HEADER_HEIGHT))
                        .child(column),
                )
                .child(
                    div().relative().flex_1().min_w_0().h_full().child(
                        div().size_full().child(page).g_enter(
                            section.into(),
                            GMotion::rise(8.),
                            cx,
                        ),
                    ),
                ),
        )
        .child(div().absolute().top_0().left_0().right_0().child(header))
        .children(over)
}
