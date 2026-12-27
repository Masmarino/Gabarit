use gpui::{
    App, FontWeight, IntoElement, RenderOnce, SharedString, Styled, Window, div, prelude::*, px,
};

use crate::motion::{GMotion, GMotionExt};
use crate::theme::{ActiveTheme, GTextExt};
use crate::tokens::text;

#[derive(IntoElement)]
pub struct GMentionCount {
    key: SharedString,
    count: usize,
    accent: bool,
}

impl GMentionCount {
    pub fn new(key: impl Into<SharedString>, count: usize) -> Self {
        GMentionCount {
            key: key.into(),
            count,
            accent: false,
        }
    }

    pub fn accent(mut self) -> Self {
        self.accent = true;
        self
    }
}

impl RenderOnce for GMentionCount {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let (ground, ink) = if self.accent {
            (colors.accent, colors.on_primary)
        } else {
            (colors.error, gpui::white())
        };
        let text = if self.count > 99 {
            "99+".to_owned()
        } else {
            self.count.to_string()
        };
        div()
            .id(SharedString::from(format!("g-mentions-{}", self.key)))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .min_w(px(16.))
            .h(px(16.))
            .px(px(4.))
            .rounded_full()
            .bg(ground)
            .text_color(ink)
            .g_text(text::CAPTION_2)
            .font_weight(FontWeight::BOLD)
            .child(gpui::Text::new_inaccessible(text.into()))
            .g_enter_on_change(
                SharedString::from(format!("g-mentions-jump-{}", self.key)),
                self.count as u64,
                GMotion::pop(),
                window,
                cx,
            )
    }
}
