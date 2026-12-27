use gpui::{App, Div, ElementId, IntoElement, SharedString, Stateful, Styled, div, prelude::*, px};

use crate::divider::GDivider;
use crate::glass::{self, GMaterial};
use crate::hover::GHover as _;
use crate::keyboard::GReachable as _;
use crate::motion;
use crate::theme::{ActiveTheme, alpha};

pub const TILE: f32 = 24.;
pub const TILE_RADIUS: f32 = 6.;
pub const MARGIN: f32 = 4.;
pub const GAP: f32 = 8.;
pub(crate) const HEIGHT: f32 = TILE + 2. * MARGIN;
pub const RADIUS: f32 = TILE_RADIUS + MARGIN;

const MARK_HEIGHT: f32 = 2.;
const MARK_GAP: f32 = 1.;
const LINE: f32 = 14.;
const DOT: f32 = 4.;

pub fn dock(id: impl Into<ElementId>, label: impl Into<SharedString>, cx: &App) -> Stateful<Div> {
    glass::panel(GMaterial::liquid(), RADIUS, cx)
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .gap(px(GAP))
        .h(px(HEIGHT))
        .px(px(MARGIN))
        .role(gpui::Role::TabList)
        .aria_label(label)
}

pub fn tiles(id: impl Into<ElementId>) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .gap(px(GAP))
        .min_w_0()
        .h(px(HEIGHT))
}

pub fn tile(id: impl Into<ElementId>, chosen: bool, cx: &App) -> Stateful<Div> {
    div()
        .id(id)
        .relative()
        .flex()
        .flex_col()
        .flex_none()
        .min_w(px(TILE))
        .h(px(TILE))
        .rounded(px(TILE_RADIUS))
        .cursor_pointer()
        .hover_ring(cx)
        .role(gpui::Role::Tab)
        .aria_selected(chosen)
        .reachable(cx)
}

pub fn icon_tile(
    id: impl Into<ElementId>,
    icon: &'static str,
    size: f32,
    cx: &App,
) -> Stateful<Div> {
    let bars = cx.theme().bars;
    div()
        .id(id)
        .relative()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(TILE))
        .rounded(px(TILE_RADIUS))
        .cursor_pointer()
        .hover_veil_of(bars.hover)
        .role(gpui::Role::Button)
        .reachable(cx)
        .child(crate::icon(icon, px(size), bars.text))
}

pub fn mark(key: &str, chosen: bool, new: bool, cx: &App) -> Div {
    let ink = if cx.theme().is_dark() {
        gpui::white()
    } else {
        cx.theme().colors.ink
    };
    let width = match (chosen, new) {
        (true, _) => LINE,
        (false, true) => DOT,
        _ => 0.,
    };
    let mark = motion::spring_to(
        div()
            .h(px(MARK_HEIGHT))
            .rounded(px(MARK_HEIGHT / 2.))
            .bg(ink),
        SharedString::from(format!("g-dock-mark-{key}")),
        motion::SPRING,
        width,
        cx,
        |mark, width| mark.w(px(width.max(0.))),
    );
    div()
        .absolute()
        .left_0()
        .right_0()
        .bottom(px(-MARK_GAP - MARK_HEIGHT))
        .flex()
        .justify_center()
        .child(mark)
}

pub fn corner(content: impl IntoElement) -> Div {
    div().absolute().top(px(-4.)).right(px(-7.)).child(content)
}

pub fn separator(cx: &App) -> GDivider {
    GDivider::vertical(16.).color(alpha(cx.theme().bars.text, 0.22))
}

pub fn light(tile: Stateful<Div>, key: &str, chosen: bool, cx: &App) -> impl IntoElement + use<> {
    let ground = GMaterial::Selected.tint(cx);
    motion::fade_color(
        tile,
        SharedString::from(format!("g-dock-light-{key}")),
        chosen,
        alpha(ground, 0.),
        ground,
        |tile, color| tile.bg(color),
    )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GDropHint {
    Before,
    After,
    Into,
}

pub fn drop_hint(hint: GDropHint, cx: &App) -> Div {
    let accent = cx.theme().colors.accent;
    let line = || {
        div()
            .absolute()
            .top(px(4.))
            .bottom(px(4.))
            .w(px(4.))
            .rounded_full()
            .bg(accent)
    };
    match hint {
        GDropHint::Before => line().left(px(-6.)),
        GDropHint::After => line().right(px(-6.)),
        GDropHint::Into => div()
            .absolute()
            .top(px(-3.))
            .bottom(px(-3.))
            .left(px(-3.))
            .right(px(-3.))
            .rounded(px(TILE_RADIUS + 3.))
            .border_2()
            .border_color(accent)
            .bg(alpha(accent, 0.16)),
    }
}
