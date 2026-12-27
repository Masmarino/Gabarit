use std::time::Duration;

use gpui::{
    Animation, AnimationExt, AnyElement, App, Hsla, IntoElement, ParentElement, RenderOnce,
    SharedString, Styled, Window, div, px,
};

use crate::motion;
use crate::theme::ActiveTheme;

#[derive(IntoElement)]
pub struct GSpeakingRing {
    id: SharedString,
    size: f32,
    color: Option<Hsla>,
}

impl GSpeakingRing {
    pub fn new(id: impl Into<SharedString>, size: f32) -> Self {
        GSpeakingRing {
            id: id.into(),
            size,
            color: None,
        }
    }

    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }
}

impl RenderOnce for GSpeakingRing {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = self.color.unwrap_or(cx.theme().colors.success);
        let size = self.size;
        let still = div()
            .absolute()
            .top(px(-5.))
            .left(px(-5.))
            .size(px(size + 10.))
            .rounded_full()
            .border_3()
            .border_color(color);
        let wave = (!motion::reduced(cx)).then(|| {
            div()
                .absolute()
                .rounded_full()
                .border_2()
                .border_color(color)
                .with_animation(
                    self.id,
                    Animation::new(Duration::from_millis(1300)),
                    move |wave, t| {
                        let t = motion::ease_out(t);
                        let out = 5. + 12. * t;
                        wave.top(px(-out))
                            .left(px(-out))
                            .size(px(size + 2. * out))
                            .opacity(0.7 * (1. - t))
                    },
                )
        });
        div().absolute().inset_0().child(still).children(wave)
    }
}

#[derive(IntoElement)]
pub struct GPulseRings {
    id: SharedString,
    size: f32,
    count: u32,
    color: Option<Hsla>,
}

impl GPulseRings {
    pub fn new(id: impl Into<SharedString>, size: f32) -> Self {
        GPulseRings {
            id: id.into(),
            size,
            count: 2,
            color: None,
        }
    }

    pub fn count(mut self, count: u32) -> Self {
        self.count = count.max(1);
        self
    }

    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }

    fn wave(&self, rank: u32, color: Hsla) -> AnyElement {
        let period = Duration::from_millis(1600);
        let size = self.size;
        div()
            .absolute()
            .rounded_full()
            .border_2()
            .border_color(color)
            .with_animations(
                SharedString::from(format!("{}-{rank}", self.id)),
                vec![
                    Animation::new(period / self.count * rank + Duration::from_millis(1)),
                    Animation::new(period).repeat(),
                ],
                move |wave, step, t| {
                    let t = if step == 0 { 0. } else { motion::ease_out(t) };
                    let out = size / 4. * t;
                    wave.top(px(-out))
                        .left(px(-out))
                        .size(px(size + 2. * out))
                        .opacity(if step == 0 { 0. } else { 0.55 * (1. - t) })
                },
            )
            .into_any_element()
    }
}

impl RenderOnce for GPulseRings {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = self.color.unwrap_or(cx.theme().colors.accent);
        let count = if motion::reduced(cx) { 0 } else { self.count };
        div()
            .absolute()
            .inset_0()
            .children((0..count).map(|rank| self.wave(rank, color)))
    }
}
