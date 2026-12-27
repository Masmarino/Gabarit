use gpui::{
    AnyElement, App, Div, ElementId, FontWeight, IntoElement, ParentElement, RenderOnce, Role,
    SharedString, Stateful, Styled, Window, div, prelude::*, px,
};

use crate::assets::icon;
use crate::hover::GHover;
use crate::icon_tile::GIconTile;
use crate::keyboard::GReachable;
use crate::theme::{ActiveTheme, GTextExt, alpha};
use crate::tokens::{radius, text};

#[derive(IntoElement)]
pub struct GFileTile {
    icon: SharedString,
    name: SharedString,
    detail: SharedString,
    actions: Vec<AnyElement>,
}

impl GFileTile {
    pub fn new(
        icon: impl Into<SharedString>,
        name: impl Into<SharedString>,
        detail: impl Into<SharedString>,
    ) -> Self {
        GFileTile {
            icon: icon.into(),
            name: name.into(),
            detail: detail.into(),
            actions: Vec::new(),
        }
    }
}

impl ParentElement for GFileTile {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.actions.extend(elements);
    }
}

impl RenderOnce for GFileTile {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        div()
            .my(px(4.))
            .flex()
            .items_center()
            .gap(px(10.))
            .px(px(10.))
            .py(px(8.))
            .rounded(px(12.))
            .bg(alpha(colors.text_primary, 0.05))
            .child(GIconTile::new(self.icon).radius(8.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .g_text(text::CALLOUT)
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(colors.text_primary)
                            .truncate()
                            .child(self.name),
                    )
                    .child(
                        div()
                            .g_text(text::CAPTION)
                            .text_color(colors.text_secondary)
                            .child(self.detail),
                    ),
            )
            .children(self.actions)
    }
}

pub fn file_card(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    symbol: impl Into<SharedString>,
    name: impl Into<SharedString>,
    detail: impl Into<SharedString>,
    cx: &App,
) -> Stateful<Div> {
    let colors = cx.theme().colors;
    div()
        .id(id)
        .role(Role::Button)
        .aria_label(label)
        .reachable(cx)
        .flex()
        .items_center()
        .gap(px(10.))
        .w(px(220.))
        .px(px(10.))
        .py(px(8.))
        .rounded(px(radius::SM))
        .bg(colors.glass_hollow)
        .cursor_pointer()
        .hover_veil_of(colors.hover)
        .child(
            GIconTile::new(symbol)
                .size(34.)
                .icon_size(18.)
                .radius(8.)
                .ground(colors.surface),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(
                    div()
                        .truncate()
                        .g_text(text::SUBHEADLINE)
                        .text_color(colors.text_primary)
                        .child(name.into()),
                )
                .child(
                    div()
                        .g_text(text::CAPTION_2)
                        .text_color(colors.text_discret)
                        .child(detail.into()),
                ),
        )
}

pub fn file_chip(
    id: impl Into<ElementId>,
    symbol: &'static str,
    name: impl Into<SharedString>,
    detail: impl Into<SharedString>,
    kept: bool,
    cx: &App,
) -> Stateful<Div> {
    let colors = cx.theme().colors;
    let detail = detail.into();
    div()
        .id(id)
        .flex()
        .items_center()
        .gap(px(8.))
        .pl(px(8.))
        .pr(px(4.))
        .py(px(5.))
        .rounded(px(radius::SM))
        .bg(colors.glass_hollow)
        .when(!kept, |chip| chip.opacity(0.5))
        .child(icon(symbol, px(15.), colors.accent))
        .child(
            div()
                .max_w(px(220.))
                .truncate()
                .g_text(text::SUBHEADLINE)
                .text_color(colors.text_primary)
                .child(name.into()),
        )
        .when(!detail.is_empty(), |chip| {
            chip.child(
                div()
                    .g_text(text::CAPTION_2)
                    .text_color(colors.text_discret)
                    .child(detail),
            )
        })
}
