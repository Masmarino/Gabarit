use gpui::{App, Div, ElementId, InteractiveElement, Stateful, Styled, div, px};

use crate::theme::black;
use crate::window::page_corner;

pub fn page_overlay(id: impl Into<ElementId>, strength: f32, cx: &App) -> Stateful<Div> {
    div()
        .id(id)
        .occlude()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .p(px(20.))
        .rounded_br(page_corner(cx))
        .bg(black(strength))
}
