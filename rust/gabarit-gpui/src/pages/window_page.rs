use gpui::{App, IntoElement, ParentElement, Styled, Window, div};

use crate::GWindowHeader;
use crate::relief::page_ground;
use crate::window::{round_as_window, window_corners, window_frame};

pub fn window_page(
    header: GWindowHeader,
    content: impl IntoElement,
    window: &mut Window,
    cx: &mut App,
) -> gpui::AnyElement {
    let corners = window_corners(window);
    let header = header
        .leading(if cfg!(target_os = "macos") { 84. } else { 16. })
        .window_corners(f32::from(corners.top_left))
        .window_title_bar();
    let page = round_as_window(page_ground(cx), corners)
        .flex()
        .flex_col()
        .size_full()
        .child(header)
        .child(div().flex_1().min_h_0().child(content));
    window_frame(page, window, cx)
}
