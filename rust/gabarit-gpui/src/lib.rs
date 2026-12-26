//! Gabarit's components for GPUI, from SkollN's design (GabaritApple is the reference): the tokens, the ground and the
//! glass (4.0), the relief, the controls, the forms, the sheets, the bars and menus, the feedback, the long list.
//!
//! At start-up: `theme::init(cx)` (IBM Plex, the theme), `text_field::bind_keys(cx)`, and the application's assets
//! from `GAssets` (the icons). Then lay a `GGround` under the whole window and the rest on it: the panels in `GGlass`,
//! what commands and floats in `GLiquidGlass`.

pub mod assets;
pub mod avatar;
pub mod bars;
pub mod button;
pub mod chart;
pub mod controls;
pub mod corners;
pub mod feedback;
pub mod form;
pub mod glass;
pub mod ground;
pub mod hover;
pub mod icon_button;
pub mod keyboard;
pub mod list;
pub mod menu;
pub mod menu_row;
pub mod motion;
pub mod picker;
pub mod presentation;
pub mod relief;
pub mod row_action;
pub mod sheet;
pub mod text_field;
pub mod theme;
pub mod tokens;
pub mod tone;
pub mod volume;
pub mod zoom;

pub use assets::{GAssets, icon};
pub use avatar::{GAvatar, GPresence};
pub use bars::{GBarTitle, GNavTabs, GPageBand, GRailItem, GSidebarRow, GWindowHeader};
pub use button::{GButton, GButtonVariant, GCloseButton};
pub use chart::{
    GChart, GChartColor, GChartSeries, GColumns, GFigure, GGauge, GLegendRow, GMetricTile, GRings,
    GSegmentedBar, GUsageRow,
};
pub use controls::{GCheckbox, GSlider, GStepper, GToggle};
pub use corners::GCorners;
pub use feedback::{
    GBadge, GBanner, GEmptyState, GSkeleton, GToastCenter, GTone, GTypingDots, GUnreadBadge,
};
pub use form::{GForm, GFormButtons, GFormRowButton, GFormSection, GLabeledContent, GPageTitle};
pub use glass::{
    GCard, GGlass, GGlassButton, GGlassDensity, GGlassTabs, GLiquidGlass, GMaterial, GPane,
};
pub use ground::{GBackdrop, GGround, GGroundPaint};
pub use hover::{GHover, GHoverBox, GPurpose};
pub use icon_button::GIconButton;
pub use keyboard::GReachable;
pub use list::{GInsetList, GLongList, GMessageRow};
pub use menu::{
    GContextMenu, GMenu, GMenuBuilder, GMenuButton, GMenuClose, GMenuItem, GMenuPlacement,
    GSpotlight, shortcut_label,
};
pub use menu_row::GMenuRow;
pub use motion::{GLeaving, GMotion, GMotionExt};
pub use picker::GPicker;
pub use presentation::{
    GLineSpacing, GLineStyle, GLink, GMark, GMarkKind, GPresentation, GSegment, GStyleSpan,
};
pub use relief::GPointer;
pub use row_action::{GRowAction, GSettingRow};
pub use sheet::{GSheet, GSheetTitle};
pub use text_field::{GFieldFrame, GTextField, GTextInput, GTextInputEvent};
pub use theme::{ActiveTheme, GAppearance, GTextExt, GTheme};

pub use volume::GVolumeSlider;
pub use zoom::{GScaledText, GZoom, GZoomClock};

/// Everything Gabarit needs at start-up: the fonts and the theme, the text fields' keys, the text smoothing.
pub fn init(cx: &mut gpui::App) {
    theme::init(cx);
    text_field::bind_keys(cx);
    // Grayscale text smoothing everywhere, the closest to the Mac's rendering (Windows would otherwise pick ClearType for
    // most sizes). An app can still choose otherwise after `init` (`cx.set_text_rendering_mode`).
    cx.set_text_rendering_mode(gpui::TextRenderingMode::Grayscale);
}
