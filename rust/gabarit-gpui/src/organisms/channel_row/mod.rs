mod channel;
mod people;

use crate::theme::{ActiveTheme, white};
use gpui::App;

pub use channel::GChannelRow;
pub use people::{GPersonRow, GVoicePresenceRow};

fn chosen(cx: &App) -> gpui::Hsla {
    if cx.theme().is_dark() {
        white(0.10)
    } else {
        cx.theme().colors.hover
    }
}
