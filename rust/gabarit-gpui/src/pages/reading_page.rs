use gpui::{App, Div, ElementId, IntoElement, ParentElement, Stateful};

use crate::scroll::{page_column, scroll_page};

pub fn reading_page(
    id: impl Into<ElementId>,
    width: f32,
    margin: f32,
    top: f32,
    content: impl IntoElement,
    cx: &App,
) -> Stateful<Div> {
    scroll_page(id, cx).child(page_column(width, margin, top, content))
}
