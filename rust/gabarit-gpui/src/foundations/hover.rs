use gpui::{
    App, CursorStyle, Div, Entity, Focusable, Hsla, InteractiveElement, MouseButton, ParentElement,
    Pixels, Stateful, Styled, div, px,
};

use crate::glass::{control_radius, hover_edge, hover_light};
use crate::text_field::GTextInput;
use crate::theme::{ActiveTheme, alpha, legible_on};
use crate::tokens::radius;

pub trait GHover: InteractiveElement + Sized {
    fn hover_veil(self, cx: &App) -> Self {
        self.hover_veil_of(cx.theme().colors.hover)
    }

    fn hover_veil_of(self, veil: Hsla) -> Self {
        self.hover(move |style| style.bg(veil))
    }

    fn hover_wide(self, cx: &App) -> Self
    where
        Self: Styled,
    {
        let veil = cx.theme().colors.hover;
        let halo = gpui::BoxShadow::new(px(0.), px(0.), veil).spread_radius(px(6.));
        self.rounded(px(radius::ROW))
            .hover(move |style| style.shadow(vec![halo]))
    }

    fn hover_ring(self, cx: &App) -> Self {
        let ring = gpui::BoxShadow::new(px(0.), px(0.), alpha(cx.theme().colors.ink, 0.4))
            .spread_radius(px(1.5));
        self.hover(move |style| style.shadow(vec![ring]))
    }

    fn hover_dim(self) -> Self {
        self.hover(|style| style.opacity(0.78))
    }
}

impl<E: InteractiveElement> GHover for E {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GPurpose {
    Confirm,
    Remove,
}

impl GPurpose {
    pub fn colors(self, cx: &App) -> (Hsla, Hsla) {
        let colors = &cx.theme().colors;
        let ground = match self {
            GPurpose::Confirm => colors.success,
            GPurpose::Remove => colors.error,
        };
        (ground, legible_on(ground))
    }

    // GPUI does not reliably change a text's colour from its group's hover: the button's content is laid again on a cover.
    pub(crate) fn cover(
        self,
        group: &'static str,
        radius: Pixels,
        shown: bool,
        cx: &App,
    ) -> (Stateful<Div>, Hsla) {
        let (ground, ink) = self.colors(cx);
        let cover = div()
            .id("g-purpose")
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .flex()
            .items_center()
            .rounded(radius)
            .bg(ground)
            .text_color(ink)
            .whitespace_nowrap()
            .opacity(if shown { 1. } else { 0. })
            .group_hover(group, |style| style.opacity(1.));
        (cover, ink)
    }
}

const BOX: &str = "g-hovered-box";

fn box_veil(radius: Pixels, cx: &App) -> Div {
    let (veil, edge) = (hover_light(cx), hover_edge(cx));
    let radius = control_radius(radius);
    div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .rounded(radius)
        .border_1()
        .border_color(alpha(edge, 0.))
        .group_hover(BOX, move |style| style.bg(veil).border_color(edge))
}

pub trait GHoverBox: InteractiveElement + ParentElement + Styled + Sized {
    fn hovered_box(self, radius: Pixels, cx: &App) -> Self {
        self.group(BOX).child(box_veil(radius, cx))
    }

    fn focuses(self, input: &Entity<GTextInput>, cx: &App) -> Self {
        let focus = input.focus_handle(cx);
        self.cursor(CursorStyle::IBeam)
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                window.focus(&focus, cx);
                window.prevent_default();
            })
    }

    fn bordered_field(self, input: &Entity<GTextInput>, edge: Hsla, cx: &App) -> Self {
        self.focuses(input, cx)
            .hover(move |style| style.border_color(edge))
    }
}

impl<E: InteractiveElement + ParentElement + Styled> GHoverBox for E {}
