mod library;
mod track;

use crate::theme::GTextExt;
use crate::tokens::text;
use gpui::{Hsla, ParentElement, SharedString, Styled, div, prelude::*};

pub use library::{GLibraryRow, GMediaRow};
pub use track::{GQueueRow, GTrackRow};

fn titles(title: SharedString, ink: Hsla, subtitle: SharedString, ink_2: Hsla) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .child(
            div()
                .g_text(text::BODY)
                .text_color(ink)
                .truncate()
                .child(title),
        )
        .when(!subtitle.is_empty(), |column| {
            column.child(
                div()
                    .g_text(text::CAPTION)
                    .text_color(ink_2)
                    .truncate()
                    .child(subtitle),
            )
        })
}
