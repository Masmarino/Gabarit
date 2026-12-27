mod row;
mod tile;

use crate::glass::GMaterial;
use crate::hover::GHover;
use crate::keyboard::GReachable;
use crate::motion::{self};
use crate::theme::{ActiveTheme, white};
use gpui::{App, ParentElement, Role, SharedString, Stateful, Styled, Window, div, prelude::*, px};

pub use row::GConversationRow;
pub use tile::GConversationTile;

fn floor_row(
    id: SharedString,
    selected: bool,
    corners: f32,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<gpui::Div> {
    let hover = if cx.theme().is_dark() {
        white(0.05)
    } else {
        cx.theme().colors.row_hover
    };
    let chosen = GMaterial::Selected.tint(cx);
    let (hovered, on_hover) = motion::use_hover(id.clone(), window, cx);
    div()
        .id(id)
        .relative()
        .flex()
        .items_center()
        .rounded(px(corners))
        .child(motion::fading_layer(
            "g-row-hover",
            hovered && !selected,
            hover,
            px(corners),
        ))
        .child(motion::fading_layer(
            "g-row-chosen",
            selected,
            chosen,
            px(corners),
        ))
        .on_hover(on_hover)
        .cursor_pointer()
        .hover_veil(cx)
        .role(Role::ListItem)
        .aria_selected(selected)
        .reachable(cx)
}

fn hash(text: &str) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::hash::DefaultHasher::new();
    text.hash(&mut hasher);
    hasher.finish()
}
