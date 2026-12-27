use gpui::{AnyElement, Div, IntoElement, ParentElement, Styled, div};

use crate::shell::over_page;

pub fn sided_page(
    column: impl IntoElement,
    page: impl IntoElement,
    over: impl IntoIterator<Item = AnyElement>,
) -> Div {
    div()
        .relative()
        .flex()
        .size_full()
        .child(column)
        .child(page)
        .children(over.into_iter().map(over_page))
}
