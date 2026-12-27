use std::time::Duration;

use gpui::{
    Animation, AnimationExt, App, IntoElement, ParentElement, RenderOnce, Role, SharedString,
    Styled, Window, div, prelude::*, px,
};

use crate::theme::ActiveTheme;

#[derive(IntoElement)]
pub struct GTypingDots {
    label: SharedString,
    bubble: Option<f32>,
}

impl GTypingDots {
    pub fn new(label: impl Into<SharedString>) -> Self {
        GTypingDots {
            label: label.into(),
            bubble: None,
        }
    }

    pub fn in_bubble(mut self, scale: f32) -> Self {
        self.bubble = Some(scale);
        self
    }
}

impl RenderOnce for GTypingDots {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let still = cx.theme().reduce_motion;
        let bubble = self.bubble.is_some();
        let k = self.bubble.unwrap_or(1.);
        let (size, height, period, color) = if bubble {
            (7. * k, 7. * k, 1200, colors.text_secondary)
        } else {
            (6., 12., 1047, colors.accent)
        };
        div()
            .id("g-typing")
            .role(Role::Status)
            .aria_label(self.label)
            .flex()
            .items_center()
            .gap(px(4. * k))
            .h(px(height))
            .children((0..3).map(move |index| {
                let dot = div().size(px(size)).rounded_full().bg(color).relative();
                if still {
                    dot.opacity(0.6).into_any_element()
                } else {
                    dot.with_animation(
                        ("g-typing-dot", index as usize),
                        Animation::new(Duration::from_millis(period)).repeat(),
                        move |this, delta| {
                            let wave = (delta * std::f32::consts::TAU - index as f32 * 0.9).sin();
                            let (wave, rise) = if bubble {
                                (wave.max(0.), 2. * k)
                            } else {
                                ((wave + 1.) / 2., 3.)
                            };
                            this.opacity(0.35 + 0.65 * wave).top(px(-rise * wave))
                        },
                    )
                    .into_any_element()
                }
            }))
    }
}
