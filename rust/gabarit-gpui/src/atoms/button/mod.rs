mod close;
mod draw;
mod label;

use std::rc::Rc;

use gpui::{App, ClickEvent, SharedString, StatefulInteractiveElement, Window, prelude::*};

use crate::tooltip::GTooltip;

pub use close::GCloseButton;
pub use label::{GButton, GButtonVariant};

pub type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

pub mod metrics {
    pub(crate) const COMPACT: f32 = 28.0;
    pub const BUTTON: f32 = 30.0;
    pub const REGULAR: f32 = 44.0;
}

pub(crate) trait TooltipText: StatefulInteractiveElement + Sized {
    fn tooltip_text(self, text: impl Into<SharedString>) -> Self {
        let text: SharedString = text.into();
        self.tooltip(move |_window, cx| cx.new(|_| GTooltip::new(text.clone())).into())
    }
}

impl<T: StatefulInteractiveElement> TooltipText for T {}
