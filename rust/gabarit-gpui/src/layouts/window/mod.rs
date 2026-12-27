mod frame;
mod options;
mod page_corner;
mod system;

pub use crate::title_bar::window_corners;
pub use frame::{round_as_window, window_frame};
pub use options::{GWindow, framed, open_window};
pub(crate) use page_corner::page_corner;
pub use page_corner::set_page_corner;
pub use system::{hide_system_buttons, opened, panel_radius};
