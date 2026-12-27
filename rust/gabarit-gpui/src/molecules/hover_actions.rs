use gpui::{App, Div, InteractiveElement, SharedString, Styled, div, px};

use crate::theme::ActiveTheme;
use crate::tokens::radius;

pub fn hover_actions(group: impl Into<SharedString>, cx: &App) -> Div {
    div()
        .absolute()
        .top(px(6.))
        .right(px(6.))
        .flex()
        .gap(px(2.))
        .p(px(2.))
        .rounded(px(8.))
        .bg(cx.theme().colors.surface)
        .invisible()
        .group_hover(group, |style| style.visible())
}

pub fn raised_actions(group: impl Into<SharedString>, cx: &App) -> Div {
    div()
        .absolute()
        .top(px(6.))
        .right(px(8.))
        .flex()
        .gap(px(2.))
        .px(px(4.))
        .py(px(2.))
        .rounded(px(radius::SM))
        .bg(cx.theme().colors.surface)
        .shadow_sm()
        .opacity(0.)
        .group_hover(group, |style| style.opacity(1.))
}
