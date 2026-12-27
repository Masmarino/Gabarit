mod card;
mod context_menu;
mod host;
mod item;
mod keyboard;
mod pointing;
mod shortcut;
mod spotlight;
mod state;
#[cfg(test)]
mod tests;

use gpui::{App, Window};
use std::rc::Rc;

pub use card::GMenu;
pub(crate) use card::menu_shadow;
pub use context_menu::{GContextMenu, GMenuButton};
pub use host::GMenuPlacement;
pub(crate) use host::{host_closer, host_open, host_overlay, host_state, trigger_probe};
pub use item::GMenuItem;
pub use shortcut::shortcut_label;
pub use spotlight::GSpotlight;

pub type GMenuClose = Rc<dyn Fn(&mut Window, &mut App)>;

pub type GMenuBuilder = Rc<dyn Fn(GMenuClose, &mut Window, &mut App) -> GMenu>;

mod metrics {
    use crate::tokens::radius;

    pub const ROW: f32 = 30.;
    pub const RADIUS: f32 = radius::GLASS;
    pub const INSET: f32 = 5.;
    pub const ROW_RADIUS: f32 = radius::ROW;
    pub const ROW_PADDING: f32 = 9.;
    pub const TEXT: f32 = 13.;
    pub const ICON: f32 = 15.;
    pub const SHORTCUT: f32 = 12.;
    pub const TICK_COLUMN: f32 = 14.;
    pub const ICON_COLUMN: f32 = 16.;
    pub const GAP: f32 = 8.;
    pub const SEPARATOR_AIR: f32 = 4.;
    pub const SEPARATOR_INSET: f32 = 6.;
    pub const SECTION: f32 = 24.;
    pub const MIN_WIDTH: f32 = 200.;
    pub const MAX_WIDTH: f32 = 380.;
    pub const MAX_HEIGHT: f32 = 600.;
    pub const WINDOW_MARGIN: f32 = 8.;
    pub const SUBMENU_DELAY: u64 = 180;
    pub const OPEN: u64 = 180;
    pub const CLOSE: u64 = 120;
    pub const LIGHT_IN: u64 = 90;
    pub const LIGHT_OUT: u64 = 160;
}
