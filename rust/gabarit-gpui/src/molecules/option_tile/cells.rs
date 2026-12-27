use crate::assets::icon;
use crate::glass::{accent_glass, glass_layer};
use crate::hover::GHover;
use crate::keyboard::GReachable;
use crate::theme::{ActiveTheme, GTextExt, alpha};
use crate::tokens::text;
use crate::tooltip::GTooltip;
use gpui::{
    App, Background, Div, ElementId, FontWeight, Hsla, ParentElement, Role, SharedString, Stateful,
    Styled, div, prelude::*, px, transparent_black, white,
};

pub fn option_frame(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    chosen: bool,
    cx: &App,
) -> Stateful<Div> {
    let colors = cx.theme().colors;
    div()
        .id(id)
        .role(Role::RadioButton)
        .aria_label(label)
        .aria_selected(chosen)
        .reachable(cx)
        .p(px(3.))
        .rounded(px(14.))
        .border_2()
        .border_color(if chosen {
            colors.accent
        } else {
            transparent_black()
        })
        .cursor_pointer()
        .hover_veil_of(colors.row_hover)
}

pub fn option_icon(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    symbol: &'static str,
    tint: Hsla,
    chosen: bool,
    cx: &App,
) -> Stateful<Div> {
    let colors = cx.theme().colors;
    let label = label.into();
    div()
        .id(id)
        .role(Role::RadioButton)
        .aria_label(label.clone())
        .aria_selected(chosen)
        .reachable(cx)
        .flex()
        .items_center()
        .justify_center()
        .size(px(36.))
        .rounded(px(10.))
        .bg(if chosen { tint } else { alpha(tint, 0.16) })
        .border_1()
        .border_color(if chosen {
            colors.text_primary
        } else {
            transparent_black()
        })
        .cursor_pointer()
        .hover_dim()
        .tooltip(move |_, cx| cx.new(|_| GTooltip::new(label.clone())).into())
        .child(icon(symbol, px(17.), if chosen { white() } else { tint }))
}

pub fn option_cell(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    chosen: bool,
    cx: &App,
) -> Stateful<Div> {
    let colors = cx.theme().colors;
    let label = label.into();
    let (glass, ink) = if chosen {
        let (material, ink) = accent_glass(cx);
        (Some(glass_layer(material, px(999.))), ink)
    } else {
        (None, colors.text_secondary)
    };
    div()
        .id(id)
        .role(Role::RadioButton)
        .aria_label(label.clone())
        .aria_selected(chosen)
        .reachable(cx)
        .relative()
        .w(px(30.))
        .h(px(24.))
        .rounded(px(8.))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover_veil_of(colors.hover)
        .g_text(text::CAPTION)
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(ink)
        .children(glass)
        .child(label)
}

pub fn preview_tile(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    ground: impl Into<Background>,
    edged: bool,
    chosen: bool,
    cx: &App,
) -> Stateful<Div> {
    let colors = cx.theme().colors;
    let label = label.into();
    div()
        .id(id)
        .role(Role::RadioButton)
        .aria_label(label.clone())
        .aria_selected(chosen)
        .reachable(cx)
        .flex()
        .flex_col()
        .items_center()
        .gap(px(6.))
        .w(px(64.))
        .cursor_pointer()
        .hover_dim()
        .child(
            div()
                .relative()
                .p(px(3.))
                .rounded(px(13.))
                .border_2()
                .border_color(if chosen {
                    colors.accent
                } else {
                    transparent_black()
                })
                .child(
                    div()
                        .size(px(52.))
                        .rounded(px(10.))
                        .bg(ground.into())
                        .when(edged, |look| look.border_1().border_color(colors.hairline)),
                )
                .when(chosen, |frame| {
                    frame.child(
                        div()
                            .absolute()
                            .top(px(-6.))
                            .right(px(-6.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .size(px(20.))
                            .rounded_full()
                            .bg(colors.accent)
                            .border_2()
                            .border_color(colors.surface)
                            .child(icon("check", px(10.), colors.on_primary)),
                    )
                }),
        )
        .child(
            div()
                .g_text(text::CAPTION)
                .text_color(if chosen {
                    colors.accent_text
                } else {
                    colors.text_secondary
                })
                .text_center()
                .child(label),
        )
}

pub fn picked(radius: f32, chosen: bool, cx: &App) -> Div {
    div().rounded(px(radius)).when(chosen, |frame| {
        frame.border_2().border_color(cx.theme().colors.accent)
    })
}
