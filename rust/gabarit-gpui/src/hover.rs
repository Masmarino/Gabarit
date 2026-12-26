//! What answers the pointer (5.2): the hover of anything clickable, the colour of what a button does (green to confirm,
//! red to remove), and the boxes of glass and of fields whose whole surface answers.

use gpui::{
    App, CursorStyle, Div, Entity, Focusable, Hsla, InteractiveElement, MouseButton, ParentElement,
    Pixels, Stateful, Styled, div, px,
};

use crate::glass::{hover_edge, hover_light};
use crate::text_field::GTextInput;
use crate::theme::{ActiveTheme, alpha, legible_on};
use crate::tokens::radius;

/// The hover of a clickable element, one per element (GPUI keeps only one).
pub trait GHover: InteractiveElement + Sized {
    /// No ground of its own (a row, a tile, an icon): a veil of the ink.
    fn hover_veil(self, cx: &App) -> Self {
        self.hover_veil_of(cx.theme().colors.hover)
    }

    /// The veil of a given colour (what stays dark whatever the theme).
    fn hover_veil_of(self, veil: Hsla) -> Self {
        self.hover(move |style| style.bg(veil))
    }

    /// A row without margins of its own (in a form's card, a list): the veil spreads a little past its content, with
    /// the buttons' corners, and nothing moves.
    fn hover_wide(self, cx: &App) -> Self
    where
        Self: Styled,
    {
        let veil = cx.theme().colors.hover;
        let halo = gpui::BoxShadow::new(px(0.), px(0.), veil).spread_radius(px(6.));
        self.rounded(px(radius::ROW))
            .hover(move |style| style.shadow(vec![halo]))
    }

    /// A solid shape (a colour's dot, a card): a ring of the ink around it, and nothing moves.
    fn hover_ring(self, cx: &App) -> Self {
        let ring = gpui::BoxShadow::new(px(0.), px(0.), alpha(cx.theme().colors.ink, 0.4))
            .spread_radius(px(1.5));
        self.hover(move |style| style.shadow(vec![ring]))
    }

    /// A word, a lone icon, a picture: it dims a little.
    fn hover_dim(self) -> Self {
        self.hover(|style| style.opacity(0.78))
    }
}

impl<E: InteractiveElement> GHover for E {}

/// What a button does, told by its colour under the pointer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GPurpose {
    /// Confirm, save, create: green.
    Confirm,
    /// Delete, remove, leave: red.
    Remove,
}

impl GPurpose {
    /// Its solid ground, and the ink that reads on it (white at 4.5:1 or more, black otherwise).
    pub fn colors(self, cx: &App) -> (Hsla, Hsla) {
        let colors = &cx.theme().colors;
        let ground = match self {
            GPurpose::Confirm => colors.success,
            GPurpose::Remove => colors.error,
        };
        (ground, legible_on(ground))
    }

    /// The solid cover laid over a button of the group `group` (which is `relative`) while the pointer is on it. The
    /// caller lays the button's content in it again, at the same place, in the ink returned. GPUI does not change a
    /// text's colour reliably from its group's hover: hence a cover.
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

/// The group of a box and of its veil.
const BOX: &str = "g-hovered-box";

/// The veil and the edge of a box of glass under the pointer, over its glass (a ground under it would not show).
fn box_veil(radius: Pixels, cx: &App) -> Div {
    let (veil, edge) = (hover_light(cx), hover_edge(cx));
    // The flat style brings the glass capsules down to the controls' small radius: the veil too.
    let capsule = radius > px(radius::GLASS) && radius < px(radius::FULL);
    let radius = if cx.theme().flat && capsule {
        px(radius::PILL)
    } else {
        radius
    };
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

/// Boxes whose whole surface answers the pointer.
pub trait GHoverBox: InteractiveElement + ParentElement + Styled + Sized {
    /// A box of glass that answers the pointer: its veil, to lay right after the glass (the box is `relative`).
    fn hovered_box(self, radius: Pixels, cx: &App) -> Self {
        self.group(BOX).child(box_veil(radius, cx))
    }

    /// The whole box of a field gives it the keyboard, its margins and its icon too.
    fn focuses(self, input: &Entity<GTextInput>, cx: &App) -> Self {
        let focus = input.focus_handle(cx);
        self.cursor(CursorStyle::IBeam)
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                window.focus(&focus, cx);
                // A parent that takes the keyboard on a click does not take it back.
                window.prevent_default();
            })
    }

    /// A field in a bordered box: its edge shows under the pointer, and the whole box is clickable.
    fn bordered_field(self, input: &Entity<GTextInput>, edge: Hsla, cx: &App) -> Self {
        self.focuses(input, cx)
            .hover(move |style| style.border_color(edge))
    }
}

impl<E: InteractiveElement + ParentElement + Styled> GHoverBox for E {}
