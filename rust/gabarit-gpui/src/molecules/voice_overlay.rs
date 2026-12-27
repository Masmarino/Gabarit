use gpui::{
    AnyElement, App, FontWeight, IntoElement, RenderOnce, SharedString, Styled, Window, div,
    prelude::*, px,
};

use crate::assets::icon;
use crate::ring::GRing;
use crate::theme::{ActiveTheme, GTextExt, black, white};
use crate::tokens::text;

#[derive(IntoElement)]
pub struct GVoiceOverlayRow {
    name: SharedString,
    avatar: AnyElement,
    height: f32,
    speaking: bool,
    muted: bool,
}

impl GVoiceOverlayRow {
    pub fn new(name: impl Into<SharedString>, avatar: impl IntoElement, height: f32) -> Self {
        GVoiceOverlayRow {
            name: name.into(),
            avatar: avatar.into_any_element(),
            height,
            speaking: false,
            muted: false,
        }
    }

    pub fn speaking(mut self, speaking: bool) -> Self {
        self.speaking = speaking;
        self
    }

    pub fn muted(mut self, muted: bool) -> Self {
        self.muted = muted;
        self
    }
}

impl RenderOnce for GVoiceOverlayRow {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let speaking = self.speaking;
        div()
            .flex()
            .items_center()
            .gap(px(7.))
            .h(px(self.height))
            .child(GRing::new(speaking.then_some(colors.success)).child(self.avatar))
            .child(
                div()
                    .px(px(6.))
                    .py(px(1.))
                    .rounded(px(5.))
                    .bg(black(if speaking { 0.6 } else { 0.4 }))
                    .g_text(text::CALLOUT)
                    .font_weight(if speaking {
                        FontWeight::BOLD
                    } else {
                        FontWeight::MEDIUM
                    })
                    .text_color(white(if speaking { 1. } else { 0.85 }))
                    .child(self.name),
            )
            .when(self.muted, |row| {
                row.child(icon("microphone-slash", px(12.), colors.error_text))
            })
    }
}
